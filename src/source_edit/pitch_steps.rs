//! The order in which Re-enter Pitches visits a part's notes, and the keys
//! that type each pitch.

use std::collections::HashMap;

use itertools::Itertools;

use super::range_edit::ByteRange;
use crate::ast::grouped::{NoteEvent, Score};
use crate::ast::parsed::NumberedPitch;
use crate::note_spans::{collect_note_spans, NoteSourceSpan};

/// One note pitch entry stops at: every byte range it rewrites at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchStep {
    pub measure_index: usize,
    /// A tied run's fragments, or a recorded onset's fragments.
    pub ranges: Vec<ByteRange>,
    /// Whether entering a pitch must also tie the fragments together: a
    /// recorded onset crossing a barline is written as untied rests.
    pub tie_fragments: bool,
}

/// The steps of a pitch entry, and the one it starts at (`None` when no step
/// lies at or after the starting note).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchSteps {
    pub steps: Vec<PitchStep>,
    pub cursor: Option<usize>,
}

/// The rhythm take a pitch entry follows, when one was just recorded.
pub struct RecordedOnsets<'a> {
    pub part: &'a str,
    /// Each onset's fragments, in score order.
    pub onsets: &'a [Vec<ByteRange>],
}

/// The pitch entry steps of `part` within measures `first..=last`. A tied run
/// is one step, and so is each onset of `recorded` (when it is `part`'s).
/// Chords and percussion hits have no single pitch to re-enter, so they are
/// skipped. The cursor starts at `start`: the step holding it, or the first
/// one after it.
pub fn pitch_input_steps(
    source: &str,
    part: &str,
    start: &NoteSourceSpan,
    recorded: Option<&RecordedOnsets>,
    first: usize,
    last: usize,
) -> PitchSteps {
    let Ok(score) = crate::compile(source, "input.poentaro", &[]) else {
        return PitchSteps {
            steps: Vec::new(),
            cursor: None,
        };
    };
    let unpitched = unpitched_starts(&score);
    let events = collect_note_spans(&score, true)
        .spans
        .into_iter()
        .filter_map(|span| {
            let range = ByteRange {
                start_byte: span.start? as u32,
                end_byte: span.end? as u32,
            };
            (span.part_abbreviation.as_deref() == Some(part)
                && range.start_byte < range.end_byte
                && !unpitched.contains(&(range.start_byte as usize)))
            .then_some(PartEvent { span, range })
        })
        .collect_vec();
    let onsets = recorded
        .filter(|recorded| recorded.part == part)
        .map_or(&[][..], |recorded| recorded.onsets);
    let onset_of = onsets
        .iter()
        .flat_map(|fragments| {
            fragments
                .iter()
                .map(move |range| (range.start_byte, fragments))
        })
        .collect::<HashMap<_, _>>();
    let tied_runs = events.iter().into_group_map_by(|event| event.span.note_id);
    let in_measures = events
        .iter()
        .filter(|event| (first..=last).contains(&event.span.measure_index))
        .map(|event| event.range.start_byte)
        .collect::<std::collections::HashSet<_>>();
    let steps = events
        .iter()
        .filter_map(|event| {
            let onset = onset_of.get(&event.range.start_byte);
            let (ranges, tie_fragments) = match onset {
                Some(fragments)
                    if fragments.first().map(|range| range.start_byte)
                        == Some(event.range.start_byte) =>
                {
                    ((*fragments).clone(), fragments.len() > 1)
                }
                Some(_) => return None,
                None => {
                    let run = tied_runs.get(&event.span.note_id)?;
                    if !std::ptr::eq(*run.first()?, event) {
                        return None;
                    }
                    (run.iter().map(|event| event.range).collect(), false)
                }
            };
            ranges
                .iter()
                .any(|range| in_measures.contains(&range.start_byte))
                .then_some((event, ranges, tie_fragments))
        })
        .collect_vec();
    let cursor = steps
        .iter()
        .position(|(event, ranges, _)| starts_at(start, part, event, ranges));
    PitchSteps {
        steps: steps
            .into_iter()
            .map(|(event, ranges, tie_fragments)| PitchStep {
                measure_index: event.span.measure_index.max(first),
                ranges,
                tie_fragments,
            })
            .collect(),
        cursor,
    }
}

struct PartEvent {
    span: NoteSourceSpan,
    range: ByteRange,
}

/// The source starts of every chord and percussion hit in `score`.
fn unpitched_starts(score: &Score) -> std::collections::HashSet<usize> {
    score
        .measures
        .iter()
        .flat_map(|measure| &measure.parts)
        .flat_map(|row| &row.slice().notes.events)
        .filter_map(|event| match event {
            NoteEvent::Chord(chord) => Some(chord.event_span.start),
            NoteEvent::Percussion(hit) => Some(hit.event_span.start),
            NoteEvent::Note(_) | NoteEvent::Rest(_) => None,
        })
        .collect()
}

/// Whether the step at `event` holds `start` or comes after it. A starting
/// note in another part is placed by time instead.
fn starts_at(start: &NoteSourceSpan, part: &str, event: &PartEvent, ranges: &[ByteRange]) -> bool {
    match start.start {
        Some(offset) if start.part_abbreviation.as_deref() == Some(part) => {
            let offset = offset as u32;
            ranges
                .iter()
                .any(|range| range.start_byte <= offset && offset < range.end_byte)
                || event.range.start_byte > offset
        }
        _ => {
            event.span.measure_index > start.measure_index
                || (event.span.measure_index == start.measure_index
                    && event.span.timing.offset + event.span.timing.duration > start.timing.offset)
        }
    }
}

/// `steps` after the step at `cursor` was rewritten into `replacements`:
/// ranges it shared take their new spans, and later ones shift by the
/// change in length before them.
pub fn remap_pitch_steps(
    steps: Vec<PitchStep>,
    cursor: usize,
    replacements: &[ByteRange],
) -> Vec<PitchStep> {
    let changes = steps
        .get(cursor)
        .map(|step| {
            step.ranges
                .iter()
                .copied()
                .zip(replacements.iter().copied())
                .sorted_by_key(|(before, _)| before.end_byte)
                .collect_vec()
        })
        .unwrap_or_default();
    let remap = |range: ByteRange| {
        if let Some((_, after)) = changes.iter().find(|(before, _)| *before == range) {
            return *after;
        }
        let shift = changes
            .iter()
            .rev()
            .find(|(before, _)| before.end_byte <= range.start_byte)
            .map_or(0, |(before, after)| {
                i64::from(after.end_byte) - i64::from(before.end_byte)
            });
        let moved = |byte: u32| (i64::from(byte) + shift).max(0) as u32;
        ByteRange {
            start_byte: moved(range.start_byte),
            end_byte: moved(range.end_byte),
        }
    };
    steps
        .into_iter()
        .enumerate()
        .map(|(index, step)| PitchStep {
            ranges: if index == cursor {
                replacements.to_vec()
            } else {
                step.ranges.iter().copied().map(remap).collect()
            },
            ..step
        })
        .collect()
}

/// A key that types a pitch during pitch entry.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKey {
    pub key: char,
    pub degree: NumberedPitch,
    pub octave: i8,
}

/// The pitch keys, moved `shift` scale steps up (or down), and whether they
/// can move further.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKeyboard {
    pub shift: i8,
    pub keys: Vec<PitchKey>,
    pub can_shift_down: bool,
    pub can_shift_up: bool,
}

const DEGREES: [NumberedPitch; 7] = [
    NumberedPitch::One,
    NumberedPitch::Two,
    NumberedPitch::Three,
    NumberedPitch::Four,
    NumberedPitch::Five,
    NumberedPitch::Six,
    NumberedPitch::Seven,
];

/// The home row, from 6 below middle 1 up to 2 above it.
const HOME_ROW: [(char, usize, i8); 11] = [
    ('a', 5, -1),
    ('s', 6, -1),
    ('d', 0, 0),
    ('f', 1, 0),
    ('g', 2, 0),
    ('h', 3, 0),
    ('j', 4, 0),
    ('k', 5, 0),
    ('l', 6, 0),
    (';', 0, 1),
    ('\'', 1, 1),
];

/// The pitch keys moved by `shift` scale steps, clamped to one octave
/// either way.
pub fn pitch_keyboard(shift: i8) -> PitchKeyboard {
    let size = DEGREES.len() as i8;
    let shift = shift.clamp(-size, size);
    PitchKeyboard {
        shift,
        keys: HOME_ROW
            .iter()
            .filter_map(|&(key, degree, octave)| {
                let position = degree as i8 + shift;
                Some(PitchKey {
                    key,
                    degree: DEGREES.get(position.rem_euclid(size) as usize)?.clone(),
                    octave: octave + position.div_euclid(size),
                })
            })
            .collect(),
        can_shift_down: shift > -size,
        can_shift_up: shift < size,
    }
}

#[cfg(test)]
#[path = "pitch_steps_tests.rs"]
mod tests;
