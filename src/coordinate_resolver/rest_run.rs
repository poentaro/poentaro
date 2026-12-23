//! Pixel resolution for the two `GridContent` shapes that stand in for a
//! *run* of rests rather than a single written one: a collapsed
//! `MultiMeasureRest` bar, and a consolidated `implicit_fill` whole-rest
//! (see `expand_elements::push_implicit_fill_rest`). Split out of
//! `resolve.rs` to keep that file under the line-count cap.

use crate::bar_line_metrics::leftmost_stroke_offset;
use crate::compositor::types::{AbsoluteContent, AbsoluteElement};
use crate::grid_layout::types::{ColumnGeometry, GridElement, HAlign};
use crate::grid_layout::EnclosingBarLines;

/// The page x a bar line in grid column `column` is drawn at.
fn bar_line_x(geometry: &ColumnGeometry, column: u32, halign: HAlign) -> f32 {
    let position = match halign {
        HAlign::Start => 0.0,
        HAlign::Center => 0.5,
        HAlign::End => 1.0,
    };
    geometry.x_start(column as f32 + position)
}

/// The collapsed multi-measure-rest bar runs between the bar lines enclosing
/// it, `padding` (the configured `notes_horizontal_padding_pt`) away from
/// each. Both ends are measured from the *drawn* bar lines, not from the
/// bar's own column span: a bar line's column varies in width, and the line
/// may sit at either edge or the center of it, so equal insets from the span
/// would still leave visibly unequal margins.
/// `layout_spacing::multi_measure_rest_weight` reserves this same padding on
/// both ends when sizing the block's column span, so the bar never gets
/// shorter than the count label it carries.
pub(super) fn resolve_multi_measure_rest(
    count: u32,
    el: &GridElement,
    bar_lines: EnclosingBarLines,
    geometry: &ColumnGeometry,
    y: f32,
    padding: f32,
) -> AbsoluteElement {
    let opening_x = bar_line_x(
        geometry,
        el.column.saturating_sub(1),
        bar_lines.opening_halign,
    );
    let closing_x = bar_line_x(
        geometry,
        el.column + el.column_span,
        bar_lines.closing_halign,
    ) - leftmost_stroke_offset(bar_lines.closing_kind);
    AbsoluteElement {
        x: opening_x + padding,
        y,
        content: AbsoluteContent::MultiMeasureRest {
            count,
            width: (closing_x - opening_x - padding * 2.0).max(0.0),
        },
    }
}

/// An `implicit_fill` rest's `column` / `column_span` (see
/// `expand_elements::push_implicit_fill_rest`) run exactly from the bar line
/// opening the measure to the one closing it — but a bar line's own
/// rendered position sits at the *center* of its column, not its edge (see
/// `GridContent::BarLine`'s `HAlign::Center`), so the run's true left/right
/// bounds are each half a column further out than `column` /
/// `column + column_span`. `ColumnGeometry::x_start` accepts a fractional
/// column for exactly this (see its doc comment), so `± 0.5` reaches those
/// bar line centers directly. Centering the glyph between them (rather than
/// flush-left-anchoring it at the run's first column, like an ordinary
/// written rest) puts it at the center of the whole measure, matching the
/// conventional Western whole-rest engraving, regardless of how many beats
/// the run collapsed. Slightly off (by half a column) at a system's very
/// first or last measure, whose opening/closing bar line is `Start`/`End`
/// aligned instead of `Center` — not worth threading that distinction
/// through just for this cosmetic centering.
pub(super) fn resolve_implicit_fill_rest(
    dotted: bool,
    double_dotted: bool,
    column: u32,
    column_span: u32,
    geometry: &ColumnGeometry,
    y: f32,
) -> AbsoluteElement {
    let left = geometry.x_start(column as f32 - 0.5);
    let right = geometry.x_start(column as f32 + column_span as f32 + 0.5);
    AbsoluteElement {
        x: (left + right) * 0.5,
        y,
        content: AbsoluteContent::Rest {
            dotted,
            double_dotted,
            fermata: false,
            implicit_fill: true,
            symbol: crate::compiler::RestSymbol::default(),
        },
    }
}
