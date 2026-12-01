use std::collections::HashMap;

use itertools::Itertools;

use crate::compositor::types::{
    AbsoluteContent, AbsoluteElement, DominantBaseline, FontWeight, TextAnchor,
};
use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant};

use super::RenderElementParams;

pub(super) fn level(
    elem: &AbsoluteElement,
    level: &str,
    params: &RenderElementParams,
) -> Vec<SvgElement> {
    let style = params.dynamics.text;
    let x = elem.x + style.horizontal_padding_pt as f32;
    let y = elem.y - 0.24 * params.row_height;
    if let Some(glyph) = params.dynamics.outline(level) {
        return vec![SvgElement {
            x,
            y: y + 0.2 * params.dynamics_font_size,
            variant: Some(SvgVariant::DynamicLevel),
            kind: SvgKind::FilledOutline {
                path: glyph.path,
                scale: params.dynamics_font_size,
            },
        }];
    }
    vec![SvgElement {
        x,
        y,
        variant: Some(SvgVariant::DynamicLevel),
        kind: SvgKind::Text {
            content: level.to_string(),
            font_size: params.dynamics_font_size,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: style.font_family,
            weight: if style.bold {
                FontWeight::Bold
            } else {
                FontWeight::Normal
            },
            italic: style.italic,
            underline: style.underline,
        },
    }]
}

const HAIRPIN_STROKE_WIDTH: f32 = 0.8;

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
                stroke_width: HAIRPIN_STROKE_WIDTH,
            },
            variant: None,
        })
        .collect()
}

// U+1D112 (MUSICAL SYMBOL BREATH MARK), outlined from Noto Music Regular.
// The normalized outline makes the glyph portable across SVG and PDF.
// Source: https://github.com/google/fonts/blob/eb035545e0513acb2589a6a3ac38460530adabb8/ofl/notomusic/NotoMusic-Regular.ttf
// License: fonts/NotoMusic-OFL.txt.
const BREATH_OUTLINE: &str = concat!(
    "M0.3 0.447Q0.287 0.45 0.27 0.452Q0.253 0.453 0.233 0.453",
    "Q0.13 0.453 0.065 0.39Q0 0.327 0 0.233Q0 0.14 0.073 0.07",
    "Q0.147 0 0.287 0Q0.437 0 0.518 0.103Q0.6 0.207 0.6 0.357",
    "Q0.6 0.493 0.538 0.623Q0.477 0.753 0.368 0.852Q0.26 0.95 0.117 1",
    "L0.103 0.943Q0.22 0.9 0.288 0.798Q0.357 0.697 0.357 0.59Q0.357 0.493 0.3 0.447Z",
);

// Hairpins and breaths in one part band share the resolved row center.
pub(super) type HairpinSpans = HashMap<u32, Vec<(f32, f32)>>;

pub(super) fn hairpin_spans(elements: &[AbsoluteElement]) -> HairpinSpans {
    elements
        .iter()
        .filter_map(|elem| match elem.content {
            AbsoluteContent::Hairpin { width, .. } => {
                let half_stroke = HAIRPIN_STROKE_WIDTH / 2.0;
                Some((
                    elem.y.to_bits(),
                    (elem.x - half_stroke, elem.x + width + half_stroke),
                ))
            }
            _ => None,
        })
        .into_group_map()
}

pub(super) fn breath(elem: &AbsoluteElement, base: f32, hairpins: &HairpinSpans) -> SvgElement {
    let x = elem.x - 0.12 * base;
    let scale = 0.34 * base;
    let right = x + 0.6 * scale;
    let overlaps = hairpins
        .get(&elem.y.to_bits())
        .is_some_and(|spans| spans.iter().any(|&(start, end)| x <= end && right >= start));

    SvgElement {
        x,
        // Keep the bottom of the unit-height outline above the hairpin lane.
        y: if overlaps {
            elem.y - scale - HAIRPIN_STROKE_WIDTH / 2.0
        } else {
            elem.y + 0.12 * base
        },
        variant: Some(SvgVariant::Breath),
        kind: SvgKind::FilledOutline {
            path: BREATH_OUTLINE,
            scale,
        },
    }
}
