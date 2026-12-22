//! The grid element of a collapsed multi-measure rest, and which bar lines
//! enclose it.

use super::layout::MUSIC_START_COL;
use super::types::{GridContent, GridElement, HAlign, VAlign};
use crate::compiler::types::{BarLineKind, MULTI_MEASURE_REST_WIDTH};

/// The bar lines enclosing a multi-measure rest. A bar line isn't drawn at
/// the same place in its column everywhere (see [`opening_bar_line_halign`]
/// and [`closing_bar_line_halign`]), and only the block's first row carries
/// it, so the rest records what its own margins must be measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnclosingBarLines {
    pub opening_halign: HAlign,
    pub closing_halign: HAlign,
    pub closing_kind: BarLineKind,
}

impl EnclosingBarLines {
    /// Keeps `closing_kind` in step with the bar line
    /// [`super::layout::mark_final_bar_line`] turns `Final`.
    pub(crate) fn mark_final(&mut self) {
        if self.closing_halign == HAlign::End && self.closing_kind == BarLineKind::Single {
            self.closing_kind = BarLineKind::Final;
        }
    }
}

/// Where the bar line before the block starting at grid column `column`
/// sits in its own column: flush left when it opens the system, centered
/// when it closes the previous measure.
fn opening_bar_line_halign(column: u32) -> HAlign {
    if column == MUSIC_START_COL {
        HAlign::Start
    } else {
        HAlign::Center
    }
}

/// Where a measure's closing bar line sits in its own column: flush with
/// the right margin when it closes the system, centered otherwise.
pub(crate) fn closing_bar_line_halign(is_last_block: bool) -> HAlign {
    if is_last_block {
        HAlign::End
    } else {
        HAlign::Center
    }
}

/// The rest bar filling the block that starts at grid column `column`.
pub(crate) fn multi_measure_rest_element(
    column: u32,
    count: u32,
    is_last_block: bool,
    closing_kind: BarLineKind,
) -> GridElement {
    GridElement {
        column,
        column_span: MULTI_MEASURE_REST_WIDTH,
        halign: HAlign::Center,
        valign: VAlign::Center,
        content: GridContent::MultiMeasureRest {
            count,
            bar_lines: EnclosingBarLines {
                opening_halign: opening_bar_line_halign(column),
                closing_halign: closing_bar_line_halign(is_last_block),
                closing_kind,
            },
        },
    }
}
