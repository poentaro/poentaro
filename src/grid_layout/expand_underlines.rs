//! Which duration underlines run beneath a note head, and where they go.

use crate::compiler::types::{ElementContent, MeasureRow};

/// The sub-row holding underlines of `level` (0 = half-beat, 1 =
/// quarter-beat), which sit directly under the note head band (see
/// `note_part_sub_row_heights` / `chord_part_sub_row_heights`).
pub(super) fn underline_sub_row(head_sub: usize, level: u32) -> usize {
    head_sub + 1 + level as usize
}

/// How many underlines run beneath the note head at `column`: one more than
/// the deepest `Underline` level whose span covers it, or 0 if none does.
pub(super) fn underline_depth(row: &MeasureRow, column: u32) -> u32 {
    row.elements
        .iter()
        .filter_map(|el| match &el.content {
            ElementContent::Underline {
                from_column,
                last_head_column,
                level,
                ..
            } if (*from_column..=*last_head_column).contains(&column) => Some(level + 1),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}
