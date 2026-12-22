//! The bass tab view's note band: four strings tall, with no lines drawn for
//! them, each fret (and the dashes extending it) at its string's height.

use crate::compiler::types::ElementContent;
use crate::compiler::BassString;
use crate::grid_layout::types::VAlign;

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

/// Where `content` goes in its part's note band: on its string, or centered.
pub(crate) fn valign(content: &ElementContent, row_height: f32) -> VAlign {
    bass_string(content).map_or(VAlign::Center, |string| VAlign::OffCenter {
        below_pt: below_top_string(string, row_height)
            - string_spacing(row_height) * (BassString::ALL.len() - 1) as f32 / 2.0,
    })
}
