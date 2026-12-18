//! Reads `presets [ … ]`.

use itertools::Itertools;

use super::metadata::read_metadata;
use super::{content, whole};
use crate::ast::parsed::{AbbreviationReference, Notation, PartDecl};
use crate::error::{Span, Spanned};
use crate::parser::preset_parser::{
    collect_presets, finish_preset, known_parts, ParsedPresetSection, ParsedPresets, PresetFields,
};
use crate::parser::section::PresetName;
use poentaro_config::{self as config, Preset, PresetSettings, Written};

struct NamedPreset<'p> {
    name: PresetName,
    header: Span,
    settings: &'p PresetSettings,
    metadata: Option<&'p config::Metadata>,
}

pub(super) fn read_presets(
    presets: &[Written<Preset>],
    declarations: &[PartDecl],
) -> ParsedPresets {
    let named = presets
        .iter()
        .map(|preset| {
            let (name, settings, metadata) = match &preset.value {
                Preset::PresetWith { name, settings } => (name, settings, None),
                Preset::PresetWithOverriding {
                    name,
                    settings,
                    metadata,
                } => (name, settings, Some(&metadata.value)),
            };
            NamedPreset {
                name: PresetName {
                    text: name.value.clone(),
                    span: whole(name),
                },
                header: Span::new(whole(preset).start, whole(name).end),
                settings,
                metadata,
            }
        })
        .collect_vec();
    collect_presets(
        named,
        |preset| &preset.name,
        |preset| read_preset(preset, declarations),
    )
}

fn read_preset(preset: NamedPreset, declarations: &[PartDecl]) -> ParsedPresetSection {
    let (overrides, mut errors) = preset.metadata.map(read_metadata).unwrap_or_default();
    let visible = references(&preset.settings.visible_parts);
    let soloed = references(&preset.settings.soloed_parts);
    let abbreviation_references = visible.iter().chain(&soloed).cloned().collect();
    let visible_parts =
        (!visible.is_empty()).then(|| known_parts(visible, declarations, &mut errors));
    let fields = PresetFields {
        overrides,
        visible_parts,
        soloed_parts: known_parts(soloed, declarations, &mut errors),
        abbreviation_references,
        notation: notation(&preset.settings.notation),
    };
    finish_preset(preset.name, preset.header, fields, errors)
}

fn references(parts: &[Written<String>]) -> Vec<AbbreviationReference> {
    parts
        .iter()
        .map(|part| AbbreviationReference {
            abbreviation: part.value.clone(),
            span: content(part),
        })
        .collect()
}

fn notation(notation: &Written<config::Notation>) -> Option<Spanned<Notation>> {
    let value = match notation.value {
        config::Notation::Unset => return None,
        config::Notation::Numbered => Notation::Numbered,
        config::Notation::Violin => Notation::Violin,
        config::Notation::Cello => Notation::Cello,
        config::Notation::Abc => Notation::Abc,
        config::Notation::Guitar => Notation::Guitar,
        config::Notation::Harmonica => Notation::Harmonica,
    };
    Some(Spanned::new(value, whole(notation)))
}
