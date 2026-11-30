use crate::compositor::types::{
    AbsoluteElement, DominantBaseline, FontFamily, FontWeight, TextAnchor,
};
use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant};

pub(super) fn level(elem: &AbsoluteElement, level: &str, base: f32) -> Vec<SvgElement> {
    vec![SvgElement {
        x: elem.x,
        y: elem.y - 0.24 * base,
        variant: Some(SvgVariant::Text),
        kind: SvgKind::Text {
            content: level.to_string(),
            font_size: crate::grid_layout::dynamic_font_size(base),
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: FontFamily::Serif,
            weight: FontWeight::Bold,
            italic: true,
            underline: false,
        },
    }]
}

pub(super) fn hairpin(
    elem: &AbsoluteElement,
    width: f32,
    start_opening: f32,
    end_opening: f32,
    base: f32,
) -> Vec<SvgElement> {
    let center = elem.y + 0.25 * base;
    [-0.15, 0.15]
        .into_iter()
        .map(|side| SvgElement {
            x: elem.x,
            y: center + side * base * start_opening,
            kind: SvgKind::Line {
                x2: elem.x + width,
                y2: center + side * base * end_opening,
                stroke_width: 0.8,
            },
            variant: None,
        })
        .collect()
}

pub(super) fn breath(elem: &AbsoluteElement, base: f32) -> SvgElement {
    let x = elem.x;
    let y = elem.y + 0.08 * base;
    SvgElement {
        x: x + 0.05 * base,
        y,
        variant: Some(SvgVariant::Breath),
        kind: SvgKind::Path {
            control_x: x + 0.19 * base,
            control_y: y + 0.19 * base,
            end_x: x - 0.04 * base,
            end_y: y + 0.32 * base,
            stroke_width: 0.08 * base,
        },
    }
}
