//! Reads `metadata { … }` and the metadata a preset overrides.

use super::{fitting, unless_left_out};
use crate::ast::parsed::{FontFamilyChoice, Offset, ParsedMetadata, TextStyle};
use crate::error::RecoverableError;
use poentaro_config as config;

pub(super) fn read_metadata(
    metadata: &config::Metadata,
) -> (ParsedMetadata, Vec<RecoverableError>) {
    let mut errors = Vec::new();
    let errors_of = &mut errors;
    let styles = &metadata.styles;
    let mut read = ParsedMetadata {
        title: unless_left_out(&metadata.title),
        subtitle: unless_left_out(&metadata.subtitle),
        author: unless_left_out(&metadata.author),
        row_height: points(&metadata.height, errors_of),
        max_measures_per_system: match &*metadata.measures {
            config::Measures::Unset => None,
            config::Measures::Measures { count } => fitting(count, errors_of),
        },
        note_number_width: points(&metadata.number_width, errors_of),
        parts_list_columns: match &*metadata.columns {
            config::Columns::Unset => None,
            config::Columns::Columns { count } => fitting(count, errors_of),
        },
        part_label_width_pt: points(&metadata.label_width, errors_of),
        page_margin_pt: points(&metadata.margin, errors_of),
        title_style: style(&styles.title, errors_of),
        subtitle_style: style(&styles.subtitle, errors_of),
        author_style: style(&styles.author, errors_of),
        sequence_style: style(&styles.sequence, errors_of),
        part_legend_style: style(&styles.part_legend, errors_of),
        measure_number_style: style(&styles.measure_number, errors_of),
        section_label_style: style(&styles.section_label, errors_of),
        page_number_style: style(&styles.page_number, errors_of),
        running_title_style: style(&styles.running_title, errors_of),
        part_label_style: style(&styles.part_label, errors_of),
        lyrics_style: style(&styles.lyrics, errors_of),
        notes_style: style(&styles.notes, errors_of),
        chords_style: style(&styles.chords, errors_of),
        note_dash_style: style(&styles.note_dash, errors_of),
        dynamics_style: style(&styles.dynamics, errors_of),
        merge_duplicate_measures_across_parts: merges(&metadata.merging),
        hide_resting_parts: hides(&metadata.resting),
        hide_system_dividers: hides(&metadata.dividers),
        show_pinyin: shows(&metadata.pinyin),
        directive_row_offset: match &*metadata.offset {
            config::Offset::Unset => None,
            config::Offset::By { x, y } => fitting(x, errors_of)
                .zip(fitting(y, errors_of))
                .map(|(x, y)| Offset { x, y }),
        },
    };
    if let Some(size) = points(&metadata.size, errors_of) {
        read.dynamics_style.font_size = Some(size);
    }
    (read, errors)
}

pub(super) fn merges(merging: &config::Merging) -> Option<bool> {
    match merging {
        config::Merging::Unset => None,
        config::Merging::Merge => Some(true),
        config::Merging::Separate => Some(false),
    }
}

pub(super) fn hides(visibility: &config::Visibility) -> Option<bool> {
    shows(visibility).map(|shown| !shown)
}

fn shows(visibility: &config::Visibility) -> Option<bool> {
    match visibility {
        config::Visibility::Unset => None,
        config::Visibility::Show => Some(true),
        config::Visibility::Hide => Some(false),
    }
}

fn points(length: &config::Length, errors: &mut Vec<RecoverableError>) -> Option<u32> {
    match length {
        config::Length::Unset => None,
        config::Length::Points { count } => fitting(count, errors),
    }
}

fn style(style: &config::Style, errors: &mut Vec<RecoverableError>) -> TextStyle {
    TextStyle {
        font_size: points(&style.size, errors),
        horizontal_padding_pt: points(&style.horizontal, errors),
        vertical_padding_pt: points(&style.vertical, errors),
        bold: match &*style.weight {
            config::FontWeight::Unset => None,
            config::FontWeight::Regular => Some(false),
            config::FontWeight::Bold => Some(true),
        },
        italic: match &*style.slant {
            config::FontStyle::Unset => None,
            config::FontStyle::Upright => Some(false),
            config::FontStyle::Italic => Some(true),
        },
        underline: shows(&style.underline),
        font_family: match &*style.family {
            config::FontFamily::Unset => None,
            config::FontFamily::Serif => Some(FontFamilyChoice::Serif),
            config::FontFamily::SansSerif => Some(FontFamilyChoice::SansSerif),
            config::FontFamily::Monospace => Some(FontFamilyChoice::Monospace),
        },
    }
}
