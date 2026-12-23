//! Which duration underlines run beneath a note head, and where they go.

use itertools::Itertools;

use crate::compiler::types::{ElementContent, MeasureRow};
use crate::grid_layout::bass_tab_band;
use crate::grid_layout::types::{GridContent, GridElement, HAlign, VAlign};

/// One underline as drawn, in measure-relative columns.
pub(super) struct UnderlineRun {
    from_column: u32,
    last_head_column: u32,
    valign: VAlign,
}

impl UnderlineRun {
    /// An underline in the middle of its own band, as in every view but the
    /// bass tab one.
    pub(super) fn centered(from_column: u32, last_head_column: u32) -> Self {
        Self {
            from_column,
            last_head_column,
            valign: VAlign::Center,
        }
    }

    /// The underline of `level`, in a measure starting at `first_column`.
    pub(super) fn element(&self, first_column: u32, level: u32) -> GridElement {
        GridElement {
            column: first_column + self.from_column,
            column_span: self.last_head_column.saturating_sub(self.from_column) + 1,
            halign: HAlign::Start,
            valign: self.valign,
            content: GridContent::Underline { level },
        }
    }
}

/// The underline over `from_column..=last_head_column` of a bass tab row,
/// broken wherever the notes change string, each run under its own notes.
pub(super) fn runs_per_string(
    row: &MeasureRow,
    from_column: u32,
    last_head_column: u32,
    row_height: f32,
) -> Vec<UnderlineRun> {
    row.elements
        .iter()
        .filter(|element| (from_column..=last_head_column).contains(&element.column))
        .filter(|element| {
            matches!(
                element.content,
                ElementContent::NoteHead { .. } | ElementContent::Rest { .. }
            )
        })
        .map(|head| UnderlineRun {
            from_column: head.column,
            last_head_column: head.column,
            valign: bass_tab_band::underline_valign(&head.content, row_height),
        })
        .coalesce(|run, next| {
            if run.valign == next.valign {
                Ok(UnderlineRun {
                    last_head_column: next.last_head_column,
                    ..run
                })
            } else {
                Err((run, next))
            }
        })
        .collect()
}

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
