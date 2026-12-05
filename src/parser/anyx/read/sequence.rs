//! Reads `sequence [ … ]`.

use itertools::Itertools;

use crate::ast::parsed::BarLineKind;
use crate::error::RecoverableError;
use crate::error::{Span, Spanned};
use crate::parser::anyx::decoded::invalid;
use crate::parser::anyx::decoded::{content_span, decode_error, span, AbbreviationText, WordsText};
use crate::parser::score::interleaved_parser::parse_tempo_value;
use crate::parser::sequence_parser::{
    LineChoice, PartFilter, PartFilterKind, SectionOverrides, SequenceEntry, SequenceSection,
};
use poentaro_grammar::{
    self as shape, Abbreviation, DecodeError, EntryList, Flag, KeyValue, Label, LineChoices,
    SectionOverride,
};

pub(super) fn read_sequence(
    entries: &EntryList,
) -> (Option<SequenceSection>, Vec<RecoverableError>) {
    if entries.sequence_entry.is_empty() {
        return (None, Vec::new());
    }
    let mut errors = Vec::new();
    let entries = entries
        .sequence_entry
        .iter()
        .filter_map(|entry| {
            entry
                .as_ref()
                .map_err(decode_error)
                .and_then(|entry| read_entry(entry, &mut errors))
                .map_err(|error| errors.push(error))
                .ok()
        })
        .collect();
    (Some(SequenceSection { entries }), errors)
}

/// A label, optionally followed by `WITH (lines)`, then by
/// `WITHOUT [parts]` or `ONLY [parts]`, then by `SET { overrides }`. A
/// mistake inside `SET` goes to `errors` and leaves the rest of the entry.
fn read_entry(
    entry: &shape::SequenceEntry,
    errors: &mut Vec<RecoverableError>,
) -> Result<SequenceEntry, RecoverableError> {
    let (label, lines, part_filter, overrides) = match entry {
        shape::SequenceEntry::WithWithout {
            label,
            lines,
            parts,
            overrides,
            ..
        } => (
            label,
            Some(lines),
            part_filter(parts, PartFilterKind::Omit)?,
            overrides.as_ref(),
        ),
        shape::SequenceEntry::WithOnly {
            label,
            lines,
            parts,
            overrides,
            ..
        } => (
            label,
            Some(lines),
            part_filter(parts, PartFilterKind::Only)?,
            overrides.as_ref(),
        ),
        shape::SequenceEntry::With {
            label,
            lines,
            overrides,
            ..
        } => (label, Some(lines), None, overrides.as_ref()),
        shape::SequenceEntry::Without {
            label,
            parts,
            overrides,
            ..
        } => (
            label,
            None,
            part_filter(parts, PartFilterKind::Omit)?,
            overrides.as_ref(),
        ),
        shape::SequenceEntry::Only {
            label,
            parts,
            overrides,
            ..
        } => (
            label,
            None,
            part_filter(parts, PartFilterKind::Only)?,
            overrides.as_ref(),
        ),
        shape::SequenceEntry::Set {
            label, overrides, ..
        } => (label, None, None, Some(overrides)),
        shape::SequenceEntry::Label(label) => (label, None, None, None),
    };
    let (label, label_span) = match label {
        Label::Text(text) => (text.value.value.clone(), content_span(text)),
        Label::Words(words) => (words.text(" "), span(words.span)),
    };
    Ok(SequenceEntry {
        label,
        label_span,
        line_choices: lines.map(line_choices).transpose()?.unwrap_or_default(),
        part_filter,
        overrides: overrides
            .map(|overrides| section_overrides(overrides, errors))
            .unwrap_or_default(),
        span: span(entry.span()),
    })
}

/// `{ annotation "Key change", key + 1 }`. An unknown, repeated or invalid
/// field is an error and is dropped; the first of a repeated field wins.
fn section_overrides(
    overrides: &shape::SectionOverrides,
    errors: &mut Vec<RecoverableError>,
) -> SectionOverrides {
    let mut read = SectionOverrides::default();
    for field in &overrides.section_override {
        match field {
            Ok(field) => read_override(field, &mut read, errors),
            Err(error) => errors.push(decode_error(error)),
        }
    }
    read
}

fn read_override(
    field: &SectionOverride,
    read: &mut SectionOverrides,
    errors: &mut Vec<RecoverableError>,
) {
    let at = span(field.span());
    let result = match field {
        SectionOverride::Annotation { text, .. } => nonempty(text, "an annotation")
            .map(|text| set(&mut read.annotation, "annotation", text, at)),
        SectionOverride::Label { text, .. } => {
            nonempty(text, "a label").map(|text| set(&mut read.label, "label", text, at))
        }
        SectionOverride::Bpm { bpm, .. } => u32::try_from(bpm.value)
            .map_err(|_| invalid(bpm.span, "a bpm this large can't play"))
            .map(|bpm| set(&mut read.bpm, "bpm", bpm, at)),
        SectionOverride::Tempo { value, .. } => parse_tempo_value(&value.value.value)
            .ok_or_else(|| {
                invalid(
                    value.span,
                    "a tempo is written as in the score, like \"rit:80/8\" or \"accel:144/4...\"",
                )
            })
            .map(|tempo| set(&mut read.tempo, "tempo", tempo, at)),
        SectionOverride::Key { value, .. } => {
            let text = match value {
                KeyValue::Name(name) => name.value.value.clone(),
                KeyValue::Shift(shift) => format!("{:+}", shift.value),
            };
            Ok(set(&mut read.key, "key", text, at))
        }
        SectionOverride::Barline { kind, .. } => {
            let kind = match kind {
                shape::BarLineKind::Single(_) => BarLineKind::Single,
                shape::BarLineKind::Double(_) => BarLineKind::Double,
                shape::BarLineKind::Final(_) => BarLineKind::Final,
            };
            Ok(set(&mut read.bar_line, "barline", kind, at))
        }
        SectionOverride::Break { flag, .. } => {
            Ok(set(&mut read.system_break, "break", is_yes(flag), at))
        }
        SectionOverride::MergeDuplicateMeasuresAcrossParts { flag, .. } => Ok(set(
            &mut read.merge_duplicate_measures_across_parts,
            "merge duplicate measures across parts",
            is_yes(flag),
            at,
        )),
        SectionOverride::HideRestingParts { flag, .. } => Ok(set(
            &mut read.hide_resting_parts,
            "hide resting parts",
            is_yes(flag),
            at,
        )),
    };
    errors.extend(result.and_then(|result| result).err());
}

/// Sets `slot` unless an earlier field of the same `SET` already did.
fn set<T>(
    slot: &mut Option<Spanned<T>>,
    name: &str,
    value: T,
    at: Span,
) -> Result<(), RecoverableError> {
    if slot.is_some() {
        return Err(RecoverableError::anyx_invalid(
            at,
            format!("`{name}` is already set for this entry"),
        ));
    }
    *slot = Some(Spanned::new(value, at));
    Ok(())
}

fn nonempty(
    text: &shape::Spanned<anyx::StringLiteral>,
    what: &str,
) -> Result<String, RecoverableError> {
    let value = &text.value.value;
    if value.is_empty() {
        return Err(invalid(text.span, format!("{what} needs text")));
    }
    Ok(value.clone())
}

fn is_yes(flag: &Flag) -> bool {
    matches!(flag, Flag::Yes(_))
}

fn part_filter(
    parts: &shape::Spanned<Vec<Result<Abbreviation, DecodeError>>>,
    kind: PartFilterKind,
) -> Result<Option<PartFilter>, RecoverableError> {
    if parts.value.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&Abbreviation> = parts
        .value
        .iter()
        .map(|part| part.as_ref().map_err(decode_error))
        .try_collect()?;
    Ok(Some(PartFilter {
        kind,
        parts: parts.iter().map(|part| part.text()).try_collect()?,
        part_spans: parts.iter().map(|part| part.text_span()).collect(),
    }))
}

/// `([w] 2, [a] 1)`, or a lone `[w] 2`.
fn line_choices(lines: &LineChoices) -> Result<Vec<LineChoice>, RecoverableError> {
    match lines {
        LineChoices::Many(choices) => choices
            .value
            .iter()
            .map(|choice| choice.as_ref().map_err(decode_error).and_then(line_choice))
            .try_collect(),
        LineChoices::One(choice) => Ok(vec![line_choice(choice)?]),
    }
}

/// `[w] 2`: a part and the number of the line it plays.
fn line_choice(choice: &shape::LineChoice) -> Result<LineChoice, RecoverableError> {
    let line = u32::try_from(choice.line.value)
        .ok()
        .filter(|line| *line >= 1)
        .ok_or_else(|| {
            invalid(
                choice.line.span,
                "a line number counts from 1, like `[w] 2`",
            )
        })?;
    Ok(LineChoice {
        part: choice.part.text()?,
        part_span: choice.part.text_span(),
        line,
        span: span(choice.span),
    })
}
