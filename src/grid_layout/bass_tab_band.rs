//! The bass tab view's note band: four dotted strings, each fret, with its
//! dashes and underlines, at its string's height.

use crate::compiler::types::ElementContent;
use crate::compiler::BassString;
use crate::grid_layout::layout::LABEL_COLS;
use crate::grid_layout::types::{GridContent, GridElement, HAlign, VAlign};

/// From one string to the next.
fn string_spacing(row_height: f32) -> f32 {
    row_height * 0.85
}

/// What the band adds to a note part's usual, one-digit-tall note band.
pub(crate) fn extra_height(row_height: f32) -> f32 {
    string_spacing(row_height) * BassString::ALL.len() as f32 - row_height
}

/// How far below the top string `string` is.
pub(crate) fn below_top_string(string: BassString, row_height: f32) -> f32 {
    string_spacing(row_height) * string.strings_above() as f32
}

fn bass_string(content: &ElementContent) -> Option<BassString> {
    match content {
        ElementContent::NoteHead { head_label, .. } => head_label.as_ref()?.bass_string,
        ElementContent::NoteDash { bass_string, .. } => *bass_string,
        _ => None,
    }
}

/// Whether `content` is drawn on a string.
pub(crate) fn is_on_string(content: &ElementContent) -> bool {
    bass_string(content).is_some()
}

/// From the band's center down to its bottom string.
fn center_to_bottom_string(row_height: f32) -> f32 {
    string_spacing(row_height) * (BassString::ALL.len() - 1) as f32 / 2.0
}

/// How far below the band's center `string` is.
fn string_below_center(string: BassString, row_height: f32) -> f32 {
    below_top_string(string, row_height) - center_to_bottom_string(row_height)
}

/// How far below the band's center `content` goes: to its string, or not at
/// all for a rest.
fn below_center(content: &ElementContent, row_height: f32) -> f32 {
    bass_string(content).map_or(0.0, |string| string_below_center(string, row_height))
}

/// The four strings, from a system's leading barline to its closing one.
pub(crate) fn string_lines(
    column_count: u32,
    row_height: f32,
) -> impl Iterator<Item = GridElement> {
    BassString::ALL.into_iter().map(move |string| GridElement {
        column: LABEL_COLS,
        column_span: column_count - LABEL_COLS,
        halign: HAlign::Start,
        valign: VAlign::OffCenter {
            below_pt: string_below_center(string, row_height),
        },
        content: GridContent::BassString,
    })
}

/// Where `content` goes in its part's note band: on its string, or centered.
pub(crate) fn valign(content: &ElementContent, row_height: f32) -> VAlign {
    if is_on_string(content) {
        VAlign::OffCenter {
            below_pt: below_center(content, row_height),
        }
    } else {
        VAlign::Center
    }
}

/// Where the underlines of `head` go in their own bands, which lie under the
/// bottom string: raised to sit directly under `head`.
pub(crate) fn underline_valign(head: &ElementContent, row_height: f32) -> VAlign {
    VAlign::OffCenter {
        below_pt: below_center(head, row_height) - center_to_bottom_string(row_height),
    }
}
