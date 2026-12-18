//! Reads `sequence [ … ]`.

use super::metadata::{hides, merges};
use super::{content, fitting, set_text, whole};
use crate::ast::parsed::BarLineKind;
use crate::error::{RecoverableError, Spanned};
use crate::parser::score::interleaved_parser::parse_tempo_value;
use crate::parser::sequence_parser::{
    LineChoice, PartFilter, PartFilterKind, SectionOverrides, SequenceEntry, SequenceSection,
};
use poentaro_config::{
    self as config, BarLine, KeyChange, PartsPlayed, SectionChanges, Speed, SystemBreak, Written,
};

pub(super) fn read_sequence(
    entries: &[Written<config::SequenceEntry>],
) -> (Option<SequenceSection>, Vec<RecoverableError>) {
    let mut errors = Vec::new();
    let entries: Vec<SequenceEntry> = entries
        .iter()
        .map(|entry| read_entry(entry, &mut errors))
        .collect();
    let sequence = (!entries.is_empty()).then_some(SequenceSection { entries });
    (sequence, errors)
}

fn read_entry(
    entry: &Written<config::SequenceEntry>,
    errors: &mut Vec<RecoverableError>,
) -> SequenceEntry {
    let config::SequenceEntry { label, playing } = &entry.value;
    SequenceEntry {
        label: label.value.clone(),
        label_span: content(label),
        part_filter: match &*playing.parts {
            PartsPlayed::EveryPart => None,
            PartsPlayed::Without { parts } => part_filter(parts, PartFilterKind::Omit),
            PartsPlayed::WithOnly { parts } => part_filter(parts, PartFilterKind::Only),
        },
        line_choices: playing
            .lines
            .iter()
            .filter_map(|choice| line_choice(choice, errors))
            .collect(),
        overrides: section_overrides(&playing.changes, errors),
        span: whole(entry),
    }
}

fn part_filter(parts: &Written<Vec<Written<String>>>, kind: PartFilterKind) -> Option<PartFilter> {
    (!parts.is_empty()).then(|| PartFilter {
        kind,
        parts: parts.iter().map(|part| part.value.clone()).collect(),
        part_spans: parts.iter().map(content).collect(),
    })
}

fn line_choice(
    choice: &Written<config::LineChoice>,
    errors: &mut Vec<RecoverableError>,
) -> Option<LineChoice> {
    let config::LineChoice { part, line } = &choice.value;
    let number = fitting(line, errors)?;
    if number == 0 {
        errors.push(RecoverableError::anyx_invalid(
            whole(line),
            "a line number counts from 1, like `[w] 2`",
        ));
        return None;
    }
    Some(LineChoice {
        part: part.value.clone(),
        part_span: content(part),
        line: number,
        span: whole(choice),
    })
}

fn section_overrides(
    changes: &SectionChanges,
    errors: &mut Vec<RecoverableError>,
) -> SectionOverrides {
    let tempo = set_text(&changes.tempo).and_then(|text| {
        let tempo = parse_tempo_value(&text);
        if tempo.is_none() {
            errors.push(RecoverableError::anyx_invalid(
                whole(&changes.tempo),
                "a tempo is written as in the score, like \"rit:80/8\" or \"accel:144/4...\"",
            ));
        }
        tempo
    });
    SectionOverrides {
        annotation: set(&changes.annotation, set_text(&changes.annotation)),
        label: set(&changes.label, set_text(&changes.label)),
        bpm: set(
            &changes.speed,
            match &*changes.speed {
                Speed::Unset => None,
                Speed::BeatsPerMinute { count } => fitting(count, errors),
            },
        ),
        tempo: set(&changes.tempo, tempo),
        key: set(
            &changes.key,
            match &*changes.key {
                KeyChange::Unset => None,
                KeyChange::To { name } => Some(name.value.clone()),
                KeyChange::ShiftedBy { semitones } => Some(format!("{:+}", semitones.value)),
            },
        ),
        bar_line: set(
            &changes.bar_line,
            match &*changes.bar_line {
                BarLine::Unset => None,
                BarLine::Single => Some(BarLineKind::Single),
                BarLine::Double => Some(BarLineKind::Double),
                BarLine::Final => Some(BarLineKind::Final),
            },
        ),
        system_break: set(
            &changes.breaking,
            match &*changes.breaking {
                SystemBreak::Unset => None,
                SystemBreak::StartANewSystem => Some(true),
                SystemBreak::StayOnTheSameSystem => Some(false),
            },
        ),
        merge_duplicate_measures_across_parts: set(&changes.merging, merges(&changes.merging)),
        hide_resting_parts: set(&changes.resting, hides(&changes.resting)),
    }
}

fn set<T, Value>(written: &Written<T>, value: Option<Value>) -> Option<Spanned<Value>> {
    value.map(|value| Spanned::new(value, whole(written)))
}
