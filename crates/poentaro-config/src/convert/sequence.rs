//! `sequence [ … ]`.

use std::collections::HashSet;

use itertools::Itertools;

use super::metadata::{merging, resting_parts};
use super::Converter;
use poentaro_grammar::{
    BarLineKind, EntryList, KeyValue, LineChoice, LineChoices, SectionOverride, SectionOverrides,
    SequenceEntry,
};

impl Converter<'_> {
    pub(super) fn sequence(&mut self, entries: &EntryList) -> String {
        let mut written = String::new();
        for entry in &entries.sequence_entry {
            match entry {
                Err(error) => self.reject(error),
                Ok(entry) => {
                    let comments = self.comments.about(entry.span());
                    let entry = self.entry(entry);
                    written.push_str(&format!("{comments}{entry},"));
                }
            }
        }
        self.group('[', &written, ']', entries.span)
    }

    fn entry(&mut self, entry: &SequenceEntry) -> String {
        let (label, lines, parts, overrides) = match entry {
            SequenceEntry::WithWithout {
                label,
                lines,
                parts,
                overrides,
                ..
            } => (
                label,
                Some(lines),
                Some(("without", parts)),
                overrides.as_ref(),
            ),
            SequenceEntry::WithOnly {
                label,
                lines,
                parts,
                overrides,
                ..
            } => (
                label,
                Some(lines),
                Some(("with only", parts)),
                overrides.as_ref(),
            ),
            SequenceEntry::With {
                label,
                lines,
                overrides,
                ..
            } => (label, Some(lines), None, overrides.as_ref()),
            SequenceEntry::Without {
                label,
                parts,
                overrides,
                ..
            } => (label, None, Some(("without", parts)), overrides.as_ref()),
            SequenceEntry::Only {
                label,
                parts,
                overrides,
                ..
            } => (label, None, Some(("with only", parts)), overrides.as_ref()),
            SequenceEntry::Set {
                label, overrides, ..
            } => (label, None, None, Some(overrides)),
            SequenceEntry::Label(label) => (label, None, None, None),
        };
        let label = self.label(label);
        let lines = lines.map(|lines| format!("with lines {}", self.line_choices(lines)));
        let parts = parts
            // An empty list chooses no parts to leave out or keep.
            .filter(|(_, parts)| !parts.value.is_empty())
            .map(|(choice, parts)| format!("({choice} {})", self.abbreviations(&parts.value)));
        let changes = overrides.map(|overrides| self.changes(overrides));
        let playing = [lines, parts, changes].into_iter().flatten().join(", ");
        format!("play {label} {{ {playing} }}")
    }

    fn line_choices(&mut self, lines: &LineChoices) -> String {
        let choices: Vec<&LineChoice> = match lines {
            LineChoices::One(choice) => vec![choice],
            LineChoices::Many(choices) => choices
                .value
                .iter()
                .filter_map(|choice| match choice {
                    Ok(choice) => Some(choice),
                    Err(error) => {
                        self.reject(error);
                        None
                    }
                })
                .collect(),
        };
        let choices = choices
            .into_iter()
            .map(|choice| {
                let part = self.abbreviation(&choice.part.value);
                format!("{part} line {}", choice.line.value)
            })
            .join(", ");
        format!("[{choices}]")
    }

    fn changes(&mut self, overrides: &SectionOverrides) -> String {
        let mut changed = HashSet::new();
        let mut written = String::new();
        for field in &overrides.section_override {
            let field = match field {
                Ok(field) => field,
                Err(error) => {
                    self.reject(error);
                    continue;
                }
            };
            if !changed.insert(std::mem::discriminant(field)) {
                self.problem(field.span(), "this is already set for this entry");
            }
            let comments = self.comments.about(field.span());
            let field = self.change(field);
            written.push_str(&format!("{comments}{field},"));
        }
        format!(
            "changing {}",
            self.group('{', &written, '}', overrides.span)
        )
    }

    fn change(&self, field: &SectionOverride) -> String {
        match field {
            SectionOverride::Annotation { text, .. } => {
                format!("annotation {}", self.written(text.span))
            }
            SectionOverride::Label { text, .. } => format!("label {}", self.written(text.span)),
            SectionOverride::Bpm { bpm, .. } => format!("at ({} beats per minute)", bpm.value),
            SectionOverride::Tempo { value, .. } => format!("tempo {}", self.written(value.span)),
            SectionOverride::Key { value, .. } => match value {
                KeyValue::Name(name) => format!("key (to {})", self.written(name.span)),
                KeyValue::Shift(shift) => format!("key (shifted by {})", shift.value),
            },
            SectionOverride::Barline { kind, .. } => match kind {
                BarLineKind::Single(_) => "bar line (single)",
                BarLineKind::Double(_) => "bar line (double)",
                BarLineKind::Final(_) => "bar line (final)",
            }
            .to_owned(),
            SectionOverride::Break { flag, .. } => match flag.is_yes() {
                true => "(start a new system)",
                false => "(stay on the same system)",
            }
            .to_owned(),
            SectionOverride::MergeDuplicateMeasuresAcrossParts { flag, .. } => merging(flag),
            SectionOverride::HideRestingParts { flag, .. } => resting_parts(flag),
        }
    }
}
