use super::dot_glyph;
use crate::compositor::types::AbsoluteElement;
use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant};

pub(in crate::renderer::new_renderer) fn render_fermata(
    elem: &AbsoluteElement,
    octave: i8,
    accent: bool,
    size: f32,
    width: f32,
) -> [SvgElement; 2] {
    let center = elem.x + width * 0.5;
    // SVG middle alignment can place the ink above the nominal half-em.
    // Raise the dot and arc together to leave a visible gap over the glyph.
    let accent_gap = if accent {
        0.58 + upper_octave_accent_raise(octave)
    } else {
        0.0
    };
    let y = elem.y - size * (1.10 + accent_gap + 0.30 * f32::from(octave.max(0)));
    let half_width = size * 0.30;
    [
        SvgElement {
            x: center - half_width,
            y,
            variant: Some(SvgVariant::Fermata),
            kind: SvgKind::Path {
                control_x: center,
                control_y: y - size * 0.45,
                end_x: center + half_width,
                end_y: y,
                stroke_width: size * 0.055,
            },
        },
        dot_glyph(center, y, size * 0.07, SvgVariant::Fermata),
    ]
}

pub(in crate::renderer::new_renderer) fn render_accent(
    elem: &AbsoluteElement,
    octave: i8,
    size: f32,
    width: f32,
) -> [SvgElement; 2] {
    let center = elem.x + width * 0.5;
    let y = elem.y
        - size * (0.99 + 0.30 * f32::from(octave.max(0)) + upper_octave_accent_raise(octave));
    let half_width = size * 0.28;
    [-1.0, 1.0].map(|side| SvgElement {
        x: center - half_width,
        y: y + side * size * 0.11,
        variant: Some(SvgVariant::Accent),
        kind: SvgKind::Line {
            x2: center + half_width,
            y2: y,
            stroke_width: size * 0.065,
        },
    })
}

// A raised octave dot needs clearance from both the digit and the accent.
fn upper_octave_accent_raise(octave: i8) -> f32 {
    if octave > 0 {
        0.30
    } else {
        0.0
    }
}
