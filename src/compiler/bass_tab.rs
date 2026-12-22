//! Bass tab for the bass tab view: each note head's pitch as the string and
//! fret that play it on a four-string bass in standard tuning (E1 A1 D2 G2).
//!
//! A pitch usually has several places on the neck. The hand covers four
//! consecutive frets without moving and an open string needs no hand at all.
//! Each part takes the places that shift the hand the least (see
//! `least_movement_path`), weighed against staying low on the neck, where
//! bass lines are normally played: one high bar doesn't keep the rest of the
//! song up there.

use std::collections::HashMap;

use itertools::Itertools;

use super::bass_string::BassString;
use super::element_position::{apply_picks, positioned_elements, ElementPosition};
use super::least_movement_path::{least_movement_path, PathCosts};
use super::letter_names::block_keys;
use super::types::{ColumnElement, CompileResult, ElementContent, NoteHeadLabel, RestSymbol};
use crate::ast::grouped::Score;
use crate::sounding_pitch::resolve_midi_note_with_accidental;

const HIGHEST_FRET: i32 = 24;

/// Consecutive frets the hand covers without moving.
const HAND_SPAN: i32 = 4;

/// What shifting the hand by one fret costs, next to 1 for each fret up the
/// neck it is on every note. So the hand goes low and back up again only for
/// a passage of more than twice this many notes.
const SHIFT_COST: u32 = 3;

/// Where a note is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fret {
    string: BassString,
    /// Outside `0..=HIGHEST_FRET` for a pitch the bass can't play: how far
    /// below the open E string or up the G string it would be.
    number: i32,
}

impl Fret {
    fn on(string: BassString, midi: i32) -> Self {
        Self {
            string,
            number: midi - string.open_midi(),
        }
    }

    /// The fret a pitch off the neck would need.
    fn out_of_range(midi: i32) -> Self {
        let string = if midi < BassString::E.open_midi() {
            BassString::E
        } else {
            BassString::G
        };
        Self::on(string, midi)
    }

    fn label(self) -> NoteHeadLabel {
        let text = self.number.to_string();
        NoteHeadLabel {
            bass_string: Some(self.string),
            ..if (0..=HIGHEST_FRET).contains(&self.number) {
                NoteHeadLabel::playable(text)
            } else {
                NoteHeadLabel::unplayable(text)
            }
        }
    }
}

/// A fret, and where the hand is while playing it: the lowest fret it covers.
#[derive(Debug, Clone, Copy)]
struct Placement {
    fret: Fret,
    hand: i32,
}

/// Every way to play `midi`, lowest hand position first, then lowest fret.
/// An open string goes with every hand position. Empty when out of range.
fn placements(midi: i32) -> Vec<Placement> {
    (1..=HIGHEST_FRET - HAND_SPAN + 1)
        .cartesian_product(BassString::ALL)
        .map(|(hand, string)| Placement {
            fret: Fret::on(string, midi),
            hand,
        })
        .filter(|placement| {
            let number = placement.fret.number;
            number == 0 || (placement.hand..placement.hand + HAND_SPAN).contains(&number)
        })
        .collect()
}

/// A pitch plucked once: one written note, or several tied together, with
/// the dashes that extend it.
struct PluckedNote {
    note_id: Option<usize>,
    midi: i32,
    positions: Vec<ElementPosition>,
}

/// `result`, compiled from `score`, as bass tab: every note head labelled
/// with its fret and put on its string, its dashes on the same one. The fret
/// gives the octave, so octave dots are dropped. Rests become rest signs,
/// since `0` is an open string here.
pub(super) fn place_bass_tab(
    result: CompileResult,
    score: &Score,
    part_source: &Score,
) -> CompileResult {
    let picks: HashMap<ElementPosition, Fret> = plucked_notes(&result, score, part_source)
        .into_values()
        .flat_map(fretted)
        .collect();
    with_rest_signs(apply_picks(result, picks, on_string))
}

/// Each part's notes in written order, by source part index.
fn plucked_notes(
    result: &CompileResult,
    score: &Score,
    part_source: &Score,
) -> HashMap<usize, Vec<PluckedNote>> {
    let keys = block_keys(&result.blocks, score);
    let octave_offset = |part_index: usize| {
        part_source
            .measures
            .iter()
            .find_map(|measure| measure.parts.get(part_index))
            .map_or(0, |part| part.slice().octave_offset)
    };
    positioned_elements(&result.blocks).fold(HashMap::new(), |mut parts, positioned| {
        let notes: &mut Vec<PluckedNote> = parts.entry(positioned.source_part_index).or_default();
        let note_id = positioned.element.note_id;
        let held = notes
            .last_mut()
            .filter(|note| note_id.is_some() && note.note_id == note_id);
        match (&positioned.element.content, held) {
            (ElementContent::NoteHead { .. } | ElementContent::NoteDash { .. }, Some(note)) => {
                note.positions.push(positioned.position);
            }
            (
                ElementContent::NoteHead {
                    pitch,
                    accidental,
                    octave,
                    ..
                },
                None,
            ) => notes.extend(keys.get(positioned.position.block).map(|key| PluckedNote {
                note_id,
                midi: i32::from(resolve_midi_note_with_accidental(
                    pitch,
                    accidental,
                    octave.saturating_add(octave_offset(positioned.source_part_index)),
                    key,
                )),
                positions: vec![positioned.position],
            })),
            _ => {}
        }
        parts
    })
}

/// One part's notes, each element with the fret it is played on. A pitch off
/// the neck is skipped by the path, as if it weren't there.
fn fretted(notes: Vec<PluckedNote>) -> Vec<(ElementPosition, Fret)> {
    let layers = notes
        .iter()
        .map(|note| placements(note.midi))
        .filter(|placements| !placements.is_empty())
        .collect_vec();
    let path = least_movement_path(
        &layers,
        &PathCosts {
            node: |_, placement: &Placement| placement.hand.unsigned_abs(),
            movement: |from: &Placement, to: &Placement| SHIFT_COST * from.hand.abs_diff(to.hand),
        },
    );
    let mut on_path = layers
        .iter()
        .zip(path)
        .filter_map(|(layer, index)| layer.get(index))
        .map(|placement| placement.fret);
    notes
        .into_iter()
        .flat_map(|note| {
            let fret = if placements(note.midi).is_empty() {
                Fret::out_of_range(note.midi)
            } else {
                on_path
                    .next()
                    .unwrap_or_else(|| Fret::out_of_range(note.midi))
            };
            note.positions
                .into_iter()
                .map(move |position| (position, fret))
        })
        .collect()
}

fn on_string(element: ColumnElement, fret: Fret) -> ColumnElement {
    ColumnElement {
        content: match element.content {
            ElementContent::NoteHead {
                pitch,
                accidental,
                octave: _,
                dotted,
                double_dotted,
                fermata,
                accent,
                head_label: _,
            } => ElementContent::NoteHead {
                head_label: Some(fret.label()),
                pitch,
                accidental,
                octave: 0,
                dotted,
                double_dotted,
                fermata,
                accent,
            },
            ElementContent::NoteDash {
                dotted,
                double_dotted,
                bass_string: _,
            } => ElementContent::NoteDash {
                dotted,
                double_dotted,
                bass_string: Some(fret.string),
            },
            other => other,
        },
        ..element
    }
}

fn with_rest_signs(mut result: CompileResult) -> CompileResult {
    result
        .blocks
        .iter_mut()
        .flat_map(|block| &mut block.rows)
        .flat_map(|row| &mut row.elements)
        .for_each(|element| {
            if let ElementContent::Rest { symbol, .. } = &mut element.content {
                *symbol = RestSymbol::QuarterRest;
            }
        });
    result
}
