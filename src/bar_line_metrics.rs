//! Stroke sizes of every drawn bar line, shared by the renderer that draws
//! them and the coordinate resolver that keeps other ink clear of them.

use crate::ast::parsed::BarLineKind;

pub(crate) const BAR_LINE_STROKE_WIDTH: f32 = 0.5;
/// Stroke of the thick right-hand line of a [`BarLineKind::Final`] bar.
pub(crate) const FINAL_BAR_LINE_THICK_STROKE_WIDTH: f32 = 2.0;
/// Gap between the two lines of a [`BarLineKind::Double`] or
/// [`BarLineKind::Final`] bar, measured between their facing edges.
pub(crate) const DOUBLE_BAR_LINE_GAP: f32 = 1.5;

/// How far left of its anchor `x` the center of a bar line's leftmost
/// stroke sits: `0.0` for a `Single` bar, which is drawn at the anchor.
pub(crate) fn leftmost_stroke_offset(kind: BarLineKind) -> f32 {
    match kind {
        BarLineKind::Single => 0.0,
        BarLineKind::Double => BAR_LINE_STROKE_WIDTH + DOUBLE_BAR_LINE_GAP,
        BarLineKind::Final => {
            FINAL_BAR_LINE_THICK_STROKE_WIDTH + DOUBLE_BAR_LINE_GAP + BAR_LINE_STROKE_WIDTH / 2.0
        }
    }
}
