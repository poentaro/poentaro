use crate::bar_line_metrics::{
    leftmost_stroke_offset, BAR_LINE_STROKE_WIDTH, FINAL_BAR_LINE_THICK_STROKE_WIDTH,
};
use crate::compiler::types::BarLineKind;
use crate::compositor::types::AbsoluteElement;
use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant};

fn vertical_line(x: f32, y: f32, height: f32, stroke_width: f32) -> SvgElement {
    SvgElement {
        x,
        y,
        variant: Some(SvgVariant::BarLine),
        kind: SvgKind::Line {
            x2: x,
            y2: y + height,
            stroke_width,
        },
    }
}

/// A `Double` bar keeps its right line where a `Single` bar would be and
/// adds a thin line to its left. A `Final` bar is drawn thin-then-thick, with
/// the thick line's right edge flush at `elem.x` (the score's right margin
/// when it closes a system, since that bar line is `HAlign::End`).
pub(crate) fn render_bar_line(
    elem: &AbsoluteElement,
    height: &f32,
    kind: &BarLineKind,
) -> Vec<SvgElement> {
    let line = |x: f32, stroke_width: f32| vertical_line(x, elem.y, *height, stroke_width);
    let leftmost_x = elem.x - leftmost_stroke_offset(*kind);
    match kind {
        BarLineKind::Single => vec![line(elem.x, BAR_LINE_STROKE_WIDTH)],
        BarLineKind::Double => vec![
            line(leftmost_x, BAR_LINE_STROKE_WIDTH),
            line(elem.x, BAR_LINE_STROKE_WIDTH),
        ],
        BarLineKind::Final => vec![
            line(leftmost_x, BAR_LINE_STROKE_WIDTH),
            line(
                elem.x - FINAL_BAR_LINE_THICK_STROKE_WIDTH / 2.0,
                FINAL_BAR_LINE_THICK_STROKE_WIDTH,
            ),
        ],
    }
}
