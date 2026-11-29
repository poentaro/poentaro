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
