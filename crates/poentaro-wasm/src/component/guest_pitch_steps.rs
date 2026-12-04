//! Bodies for the pitch entry `Guest` methods: the steps a pitch entry
//! visits, and the keys that type each pitch.
#![allow(clippy::needless_pass_by_value)]

use super::*;
use poentaro::ast::parsed::{Accidental, NumberedPitch};

pub(super) fn pitch_input_steps(
    source: String,
    part: String,
    start: NoteSpan,
    recorded: Option<RecordedOnsets>,
    range: MeasureRangeIn,
) -> PitchSteps {
    let onsets = recorded.as_ref().map(|recorded| {
        recorded
            .onsets
            .iter()
            .map(|onset| onset.fragments.iter().map(byte_range_from_wit).collect())
            .collect::<Vec<Vec<_>>>()
    });
    let recorded = recorded
        .as_ref()
        .zip(onsets.as_deref())
        .map(|(recorded, onsets)| poentaro::source_edit::RecordedOnsets {
            part: &recorded.part,
            onsets,
        });
    let steps = poentaro::source_edit::pitch_input_steps(
        &source,
        &part,
        &super::selection_span_conversion::note_source_span_from_wit(start),
        recorded.as_ref(),
        range.start as usize,
        range.end as usize,
    );
    PitchSteps {
        steps: steps.steps.into_iter().map(pitch_step_to_wit).collect(),
        cursor: steps.cursor.map(|cursor| cursor as u32),
    }
}

pub(super) fn remap_pitch_steps(
    steps: Vec<PitchStep>,
    cursor: u32,
    replacements: Vec<ByteRange>,
) -> Vec<PitchStep> {
    poentaro::source_edit::remap_pitch_steps(
        steps
            .iter()
            .map(|step| poentaro::source_edit::PitchStep {
                measure_index: step.measure_index as usize,
                ranges: step.ranges.iter().map(byte_range_from_wit).collect(),
                tie_fragments: step.tie_fragments,
            })
            .collect(),
        cursor as usize,
        &replacements
            .iter()
            .map(byte_range_from_wit)
            .collect::<Vec<_>>(),
    )
    .into_iter()
    .map(pitch_step_to_wit)
    .collect()
}

pub(super) fn pitch_keys(shift: i8) -> PitchKeyboard {
    let keyboard = poentaro::source_edit::pitch_keyboard(shift);
    PitchKeyboard {
        shift: keyboard.shift,
        rows: keyboard
            .rows
            .into_iter()
            .map(|row| PitchKeyRow {
                indent_half_keys: row.indent_half_keys,
                semitone_row: row.semitone_row,
                keys: row
                    .keys
                    .into_iter()
                    .map(|key| PitchKey {
                        key: key.key.to_string(),
                        pitch: ReentryPitch {
                            degree: pitch_degree(&key.pitch.degree),
                            accidental: pitch_accidental(&key.pitch.accidental),
                            octave: key.pitch.octave,
                        },
                    })
                    .collect(),
            })
            .collect(),
        can_shift_down: keyboard.can_shift_down,
        can_shift_up: keyboard.can_shift_up,
    }
}

fn byte_range_from_wit(range: &ByteRange) -> poentaro::source_edit::ByteRange {
    poentaro::source_edit::ByteRange {
        start_byte: range.start_byte,
        end_byte: range.end_byte,
    }
}

fn pitch_step_to_wit(step: poentaro::source_edit::PitchStep) -> PitchStep {
    PitchStep {
        measure_index: step.measure_index as u32,
        ranges: step
            .ranges
            .into_iter()
            .map(|range| ByteRange {
                start_byte: range.start_byte,
                end_byte: range.end_byte,
            })
            .collect(),
        tie_fragments: step.tie_fragments,
    }
}

fn pitch_degree(degree: &NumberedPitch) -> PitchDegree {
    match degree {
        NumberedPitch::One => PitchDegree::One,
        NumberedPitch::Two => PitchDegree::Two,
        NumberedPitch::Three => PitchDegree::Three,
        NumberedPitch::Four => PitchDegree::Four,
        NumberedPitch::Five => PitchDegree::Five,
        NumberedPitch::Six => PitchDegree::Six,
        NumberedPitch::Seven => PitchDegree::Seven,
    }
}

fn pitch_accidental(accidental: &Accidental) -> PitchAccidental {
    match accidental {
        Accidental::Natural => PitchAccidental::Natural,
        Accidental::Sharp => PitchAccidental::Sharp,
        Accidental::Flat => PitchAccidental::Flat,
    }
}
