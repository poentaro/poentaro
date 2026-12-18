//! `preset "Name" { … }`.

use super::metadata::Metadata;
use super::{Converter, Fields};
use poentaro_grammar::{DocumentPreset, Keyed, Notation, PresetField};

impl Converter<'_> {
    pub(super) fn preset(&mut self, preset: &DocumentPreset) -> String {
        let mut settings = Fields::default();
        let mut metadata = Metadata::default();
        for field in &preset.fields.preset_field {
            let field = match field {
                Ok(PresetField::Metadata(field)) => {
                    self.metadata_field(&mut metadata, Ok(field));
                    continue;
                }
                Ok(field) => field,
                Err(error) => {
                    self.reject(error);
                    continue;
                }
            };
            let comments = self.comments.about(Keyed::span(field));
            let key = field.key_words();
            let value = match field {
                PresetField::VisibleParts { parts, .. }
                | PresetField::SoloedParts { parts, .. } => self.abbreviations(&parts.abbreviation),
                PresetField::Notation { notation, .. } => format!("({})", notation_name(notation)),
                PresetField::Metadata(_) => continue,
            };
            settings.set(key.clone(), comments, &format!("{key} {value}"));
        }
        let name = self.written(preset.name.span).to_owned();
        let settings = self.group('{', &settings.text(), '}', preset.fields.span);
        match metadata.is_empty() {
            true => format!("preset {name} with {settings}"),
            false => format!(
                "preset {name} with {settings} overriding {{{}}}",
                metadata.fields()
            ),
        }
    }
}

fn notation_name(notation: &Notation) -> &'static str {
    match notation {
        Notation::Numbered(_) | Notation::Jianpu(_) => "numbered",
        Notation::Violin(_) => "violin",
        Notation::Cello(_) => "cello",
        Notation::Abc(_) => "abc",
        Notation::Guitar(_) => "guitar",
        Notation::Harmonica(_) => "harmonica",
    }
}
