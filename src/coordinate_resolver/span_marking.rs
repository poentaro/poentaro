use crate::compositor::types::{AbsoluteContent, AbsoluteElement};
use crate::grid_layout::types::{ColumnGeometry, GridContent, GridElement};

use super::resolve::RowResolveConfig;

/// The glyph anchor of a span's last column, mirroring `start_center`'s
/// `geometry.glyph_left_anchor_x(el.column as f32, ...)` but for `el.column +
/// el.column_span - 1`.
fn span_end_center(geometry: &ColumnGeometry, el: &GridElement, padding: f32) -> f32 {
    geometry.glyph_left_anchor_x(el.column as f32 + el.column_span as f32 - 1.0, padding)
}

/// Handles the underline/tie/slur variants, whose x-extent is defined in
/// terms of column centers/edges rather than the halign/valign math above.
/// Returns `None` for every other `GridContent` variant.
pub(super) fn resolve_span_marking(
    el: &GridElement,
    y: f32,
    geometry: &ColumnGeometry,
    config: RowResolveConfig,
) -> Option<AbsoluteElement> {
    // A span marking's own glyph anchor keys off the note's *center*, unlike
    // the flush-left glyphs above (which draw `TextAnchor::Start` at exactly
    // `padding - bearing`, see `flush_left_padding`). A span can cover notes of differing
    // pitches/widths, so per-glyph bearing tracking isn't practical here;
    // this approximates the note's center with the same flat
    // `note_number_width` nominal box the renderer itself uses (see
    // `center` in `glyph_renderers.rs::render_note_head`).
    let padding = config.paddings.notes + config.note_number_width * 0.5;
    match &el.content {
        GridContent::Underline { level } => {
            let start_center = geometry.glyph_left_anchor_x(el.column as f32, padding);
            let end_center = span_end_center(geometry, el, padding);
            // The half-`note_number_width` pad on each end assumes there's a
            // neighboring note column to bleed into, same as any other note
            // glyph. That's not true at a measure boundary — the column just
            // past the span may belong to a `BarLine`, whose rod is far
            // narrower than a note's — so clamp each end to the span's own
            // column edges (`geometry.x_start`) rather than let the pad
            // overshoot into whatever sits next door.
            let span_left = geometry.x_start(el.column as f32);
            let span_right = geometry.x_start(el.column as f32 + el.column_span as f32);
            let ul_x = (start_center - config.note_number_width * 0.5).max(span_left);
            let ul_right = (end_center + config.note_number_width * 0.5).min(span_right);
            Some(AbsoluteElement {
                x: ul_x,
                y,
                content: AbsoluteContent::Underline {
                    width: ul_right - ul_x,
                    level: *level,
                },
            })
        }
        GridContent::TieOrSlur { kind } => {
            let start_center = geometry.glyph_left_anchor_x(el.column as f32, padding);
            let end_center = span_end_center(geometry, el, padding);
            Some(AbsoluteElement {
                x: start_center,
                y,
                content: AbsoluteContent::TieOrSlur {
                    kind: kind.clone(),
                    width: end_center - start_center,
                },
            })
        }
        GridContent::TieOrSlurTail { kind } => {
            let start_center = geometry.glyph_left_anchor_x(el.column as f32, padding);
            let system_right_edge = geometry.x_start(el.column as f32 + el.column_span as f32);
            Some(AbsoluteElement {
                x: start_center,
                y,
                content: AbsoluteContent::TieOrSlur {
                    kind: kind.clone(),
                    width: system_right_edge - start_center,
                },
            })
        }
        GridContent::TieOrSlurHead { kind } => {
            let system_left_edge = geometry.x_start(el.column as f32);
            let end_center = span_end_center(geometry, el, padding);
            Some(AbsoluteElement {
                x: system_left_edge,
                y,
                content: AbsoluteContent::TieOrSlur {
                    kind: kind.clone(),
                    width: end_center - system_left_edge,
                },
            })
        }
        GridContent::TupletBracket { label } => {
            let start_center = geometry.glyph_left_anchor_x(el.column as f32, padding);
            let end_center = span_end_center(geometry, el, padding);
            Some(AbsoluteElement {
                x: start_center,
                y,
                content: AbsoluteContent::TupletBracket {
                    label: label.clone(),
                    width: end_center - start_center,
                },
            })
        }
        GridContent::TempoExtender {
            marking_width,
            ends_at_note,
        } => resolve_tempo_extender(el, y, geometry, *marking_width, *ends_at_note, config),
        _ => resolve_part_mark(el, y, geometry, padding),
    }
}

fn resolve_tempo_extender(
    el: &GridElement,
    y: f32,
    geometry: &ColumnGeometry,
    marking_width: f32,
    ends_at_note: bool,
    config: RowResolveConfig,
) -> Option<AbsoluteElement> {
    let start_gap = if marking_width > 0.0 {
        TEMPO_EXTENDER_GAP
    } else {
        0.0
    };
    let x = geometry.x_start(el.column as f32) + marking_width + start_gap;
    let last = span_last_column(el);
    let end = if ends_at_note {
        let padding = config.paddings.notes + config.note_number_width * 0.5;
        geometry.glyph_left_anchor_x(last, padding) - config.note_number_width * 0.5
    } else {
        geometry.x_start(last)
    } - TEMPO_EXTENDER_GAP;
    (end > x).then_some(AbsoluteElement {
        x,
        y,
        content: AbsoluteContent::TempoExtender { width: end - x },
    })
}

/// Clear space between a tempo extender and the marking or note beside it.
const TEMPO_EXTENDER_GAP: f32 = 3.0;

fn span_last_column(el: &GridElement) -> f32 {
    (el.column + el.column_span - 1) as f32
}

fn resolve_part_mark(
    el: &GridElement,
    y: f32,
    geometry: &ColumnGeometry,
    padding: f32,
) -> Option<AbsoluteElement> {
    match &el.content {
        GridContent::Breath => Some(AbsoluteElement {
            x: geometry.x_start(el.column as f32),
            y,
            content: AbsoluteContent::Breath,
        }),
        GridContent::DynamicLevel(level) => Some(AbsoluteElement {
            x: geometry.glyph_left_anchor_x(el.column as f32, padding),
            y,
            content: AbsoluteContent::DynamicLevel(level),
        }),
        GridContent::Hairpin {
            start_at_barline,
            end_at_barline,
            start_opening,
            end_opening,
        } => {
            let anchor = |column: f32, at_barline| {
                if at_barline {
                    0.5 * (geometry.x_start(column) + geometry.x_start(column + 1.0))
                } else {
                    geometry.glyph_left_anchor_x(column, padding)
                }
            };
            let x = anchor(el.column as f32, *start_at_barline);
            let end = anchor((el.column + el.column_span - 1) as f32, *end_at_barline);
            (end > x).then_some(AbsoluteElement {
                x,
                y,
                content: AbsoluteContent::Hairpin {
                    width: end - x,
                    start_opening: *start_opening,
                    end_opening: *end_opening,
                },
            })
        }
        _ => None,
    }
}

// The grid has already combined each hairpin's same-system continuations.
pub(super) fn separate_touching_hairpins(elements: &mut [AbsoluteElement]) {
    const HALF_GAP_PT: f32 = 2.0;
    // Computing the previous endpoint from its width can round the shared anchor.
    const ANCHOR_EPSILON_PT: f32 = 0.001;

    let hairpins = elements.iter_mut().filter_map(|element| {
        if let AbsoluteContent::Hairpin { width, .. } = &mut element.content {
            Some((&mut element.x, width))
        } else {
            None
        }
    });

    let mut previous: Option<(&mut f32, &mut f32)> = None;
    for (start, width) in hairpins {
        if let Some((previous_start, previous_width)) = previous {
            let previous_end = *previous_start + *previous_width;
            if (previous_end - *start).abs() <= ANCHOR_EPSILON_PT {
                // Keep even very short wedges visible.
                *previous_width -= HALF_GAP_PT.min(*previous_width * 0.25);
                let inset = HALF_GAP_PT.min(*width * 0.25);
                *start += inset;
                *width -= inset;
            }
        }
        previous = Some((start, width));
    }
}
