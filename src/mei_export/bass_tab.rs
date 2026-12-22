//! Bass tab: which string and fret plays each note of a part on a four-string
//! bass in standard tuning (E1 A1 D2 G2), and how a tab staff writes it.
//!
//! A pitch usually has several places on the neck. The hand covers four
//! consecutive frets without moving and an open string needs no hand at all.
//! Each part takes the places that shift the hand the least (see
//! `least_movement_path`), weighed against staying low on the neck, where
//! bass lines are normally played: one high bar doesn't keep the rest of the
//! song up there.

use super::part_slice;
use super::pitch::sounding_midi;
use super::timed_event::timed_events;
use crate::ast::grouped::{MultiPartMeasure, NoteEvent, PartSlice, Score};
use crate::ast::parsed::KeyChange;
use crate::compiler::least_movement_path::{least_movement_path, PathCosts};
use crate::serializer::UNPLAYABLE_FILL;
use itertools::Itertools;
use std::collections::HashMap;

/// MEI `staffDef` attributes of a bass tab staff. `tab.guitar` is Verovio's
/// name for number tablature on any fretted instrument.
pub(super) const STAFF_ATTRIBUTES: &str = r#"lines="4" notationtype="tab.guitar" clef.shape="TAB""#;

/// One string of the bass.
#[derive(Debug, Clone, Copy)]
struct BassString {
    /// MEI `@tab.course`: 1 is the top line, the highest string.
    course: u8,
    open_midi: i32,
}

const G_STRING: BassString = BassString {
    course: 1,
    open_midi: 43,
};
const D_STRING: BassString = BassString {
    course: 2,
    open_midi: 38,
};
const A_STRING: BassString = BassString {
    course: 3,
    open_midi: 33,
};
const E_STRING: BassString = BassString {
    course: 4,
    open_midi: 28,
};

/// Highest string first, so a pitch's lowest fret comes first.
const STRINGS: [BassString; 4] = [G_STRING, D_STRING, A_STRING, E_STRING];

const HIGHEST_FRET: i32 = 24;

/// Consecutive frets the hand covers without moving.
const HAND_SPAN: i32 = 4;

/// What shifting the hand by one fret costs, next to 1 for each fret up the
/// neck it is on every note. So the hand goes low and back up again only for
/// a passage of more than twice this many notes.
const SHIFT_COST: u32 = 3;

/// Where a note is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fret {
    course: u8,
    /// Outside `0..=HIGHEST_FRET` for a pitch the bass can't play: how far
    /// below the open E string or up the G string it would be.
    number: i32,
}

impl Fret {
    fn on(string: BassString, midi: i32) -> Self {
        Self {
            course: string.course,
            number: midi - string.open_midi,
        }
    }

    fn is_playable(self) -> bool {
        (0..=HIGHEST_FRET).contains(&self.number)
    }

    /// MEI `<note>` attributes, red when the bass can't play it.
    pub(super) fn attributes(self) -> String {
        let color = if self.is_playable() {
            String::new()
        } else {
            format!(" color=\"{UNPLAYABLE_FILL}\"")
        };
        format!(
            "tab.course=\"{}\" tab.fret=\"{}\"{color}",
            self.course, self.number
        )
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
        .cartesian_product(STRINGS)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NotePosition {
    measure_index: usize,
    event_index: usize,
}

/// A pitch played once: one written note, or several tied together.
struct PluckedNote {
    midi: i32,
    positions: Vec<NotePosition>,
    ties_on: bool,
}

/// One part's frets.
pub(super) struct BassTab {
    frets: HashMap<NotePosition, Fret>,
}

impl BassTab {
    pub(super) fn for_part(score: &Score, name: &str, octave_offset: i8) -> Self {
        let (playable, unplayable): (Vec<_>, Vec<_>) = plucked_notes(score, name, octave_offset)
            .into_iter()
            .map(|note| {
                let placements = placements(note.midi);
                PlacedNote { note, placements }
            })
            .partition(|placed| !placed.placements.is_empty());
        let layers = playable
            .iter()
            .map(|placed| placed.placements.clone())
            .collect_vec();
        let path = least_movement_path(
            &layers,
            &PathCosts {
                node: |_, placement: &Placement| placement.hand.unsigned_abs(),
                movement: |from: &Placement, to: &Placement| {
                    SHIFT_COST * from.hand.abs_diff(to.hand)
                },
            },
        );
        let on_path = playable
            .into_iter()
            .zip(path)
            .filter_map(|(placed, index)| {
                let fret = placed.placements.get(index)?.fret;
                Some(FrettedNote {
                    note: placed.note,
                    fret,
                })
            });
        let out_of_range = unplayable.into_iter().map(|placed| {
            let string = if placed.note.midi < E_STRING.open_midi {
                E_STRING
            } else {
                G_STRING
            };
            FrettedNote {
                fret: Fret::on(string, placed.note.midi),
                note: placed.note,
            }
        });
        Self {
            frets: on_path
                .chain(out_of_range)
                .flat_map(|FrettedNote { note, fret }| {
                    note.positions
                        .into_iter()
                        .map(move |position| (position, fret))
                })
                .collect(),
        }
    }

    pub(super) fn fret(&self, measure_index: usize, event_index: usize) -> Option<Fret> {
        self.frets
            .get(&NotePosition {
                measure_index,
                event_index,
            })
            .copied()
    }
}

struct PlacedNote {
    note: PluckedNote,
    placements: Vec<Placement>,
}

struct FrettedNote {
    note: PluckedNote,
    fret: Fret,
}

fn plucked_notes(score: &Score, name: &str, octave_offset: i8) -> Vec<PluckedNote> {
    score
        .measures
        .iter()
        .enumerate()
        .scan(KeyChange::default(), |key, (measure_index, measure)| {
            if let Some(change) = &measure.key {
                *key = change.clone();
            }
            Some(measure_notes(
                measure,
                measure_index,
                name,
                octave_offset,
                key,
            ))
        })
        .flatten()
        .coalesce(|mut held, next| {
            if held.ties_on && held.midi == next.midi {
                held.positions.extend(next.positions);
                held.ties_on = next.ties_on;
                Ok(held)
            } else {
                Err((held, next))
            }
        })
        .collect()
}

fn measure_notes(
    measure: &MultiPartMeasure,
    measure_index: usize,
    name: &str,
    octave_offset: i8,
    key: &KeyChange,
) -> Vec<PluckedNote> {
    part_slice(measure, name)
        .into_iter()
        .flat_map(|slice| slice.notes.events.iter().enumerate())
        .filter_map(|(event_index, event)| match event {
            NoteEvent::Note(note) => Some(PluckedNote {
                midi: sounding_midi(
                    &note.pitch,
                    &note.accidental,
                    i32::from(note.octave) + i32::from(octave_offset),
                    key,
                ),
                positions: vec![NotePosition {
                    measure_index,
                    event_index,
                }],
                ties_on: note.tie_to_next(),
            }),
            NoteEvent::Rest(_) | NoteEvent::Chord(_) | NoteEvent::Percussion(_) => None,
        })
        .collect()
}

/// The accents of one part's measure, over its rhythm stems. Verovio blanks
/// the string lines behind an `@artic` on a tab note, so they're written as
/// directions instead.
pub(super) fn accents_xml(slice: &PartSlice, staff_number: usize, meter_unit: u8) -> String {
    timed_events(slice, meter_unit)
        .filter(|timed| matches!(timed.event, NoteEvent::Note(note) if note.accent))
        .map(|timed| {
            format!(
                "<dir staff=\"{staff_number}\" tstamp=\"{}\" place=\"above\"><rend halign=\"center\" fontstyle=\"normal\">&gt;</rend></dir>\n",
                timed.timestamp
            )
        })
        .join("")
}
