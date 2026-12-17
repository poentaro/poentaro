//! Fits the part-label column to the score's own part labels: as wide as the
//! widest label drawn in any system, so every system's music starts at the
//! same x and no label runs into it.

use super::layout::pack_into_systems;
use super::PageFrame;
use crate::compiler::types::{MeasureBlock, MeasureRow};
use crate::font_metrics::{text_width_for_family, SYNTHETIC_BOLD_WIDTH_RATIO};
use crate::render_config::RenderConfig;
use itertools::Itertools;

/// Space on each side of the widest label, as a ratio of the label's font
/// size.
const PART_LABEL_GAP_RATIO: f32 = 0.25;

/// The score's systems, packed beside the part-label column in `frame`.
pub(super) struct PackedSystems {
    pub(super) systems: Vec<Vec<MeasureBlock>>,
    pub(super) frame: PageFrame,
}

/// Packs `blocks` into systems, then makes the part-label column just wide
/// enough for every label they draw.
///
/// Which parts share a row, and so a joined label like `S A`, depends on
/// which measures share a system. So this packs beside the widest label any
/// packing could draw, then narrows the column to the widest one drawn. The
/// systems still fit, since their music only gains room. Repacking into that
/// room would rarely fit another measure, and doubles the packing time.
pub(super) fn pack_beside_part_labels(
    blocks: &[MeasureBlock],
    config: &RenderConfig,
    page_width_pt: f32,
) -> PackedSystems {
    let frame = PageFrame {
        margin_pt: config.page_margin_pt as f32,
        part_label_width_pt: widest_possible_label_pt(blocks, config),
    };
    let systems = pack_into_systems(blocks, config, frame.usable_music_width_pt(page_width_pt));
    let part_label_width_pt = widest_drawn_label_pt(&systems, config);
    PackedSystems {
        systems,
        frame: PageFrame {
            part_label_width_pt,
            ..frame
        },
    }
}

/// The column width for the labels `systems` draw. A row's label comes from
/// its system's first measure (see `expand::expand_note_part`).
fn widest_drawn_label_pt(systems: &[Vec<MeasureBlock>], config: &RenderConfig) -> f32 {
    systems
        .iter()
        .filter_map(|system| system.first())
        .flat_map(|block| &block.rows)
        .map(|row| label_column_width_pt(&row.label, config))
        .fold(0.0, f32::max)
}

/// The column width no packing of `blocks` can outgrow: every row labelled
/// with all the parts merged into it.
fn widest_possible_label_pt(blocks: &[MeasureBlock], config: &RenderConfig) -> f32 {
    blocks
        .iter()
        .flat_map(|block| &block.rows)
        .map(|row| label_column_width_pt(&fully_joined_label(row), config))
        .fold(0.0, f32::max)
}

fn fully_joined_label(row: &MeasureRow) -> String {
    std::iter::once(row)
        .chain(&row.absorbed_rows)
        .map(|row| row.label.as_str())
        .join(" ")
}

/// `label`'s rendered width plus the gap on each side; nothing for a row
/// that draws no label.
fn label_column_width_pt(label: &str, config: &RenderConfig) -> f32 {
    if label.is_empty() {
        return 0.0;
    }
    let font_size = config.part_label_font_size as f32;
    let bold_ratio = if config.part_label_bold {
        SYNTHETIC_BOLD_WIDTH_RATIO
    } else {
        1.0
    };
    text_width_for_family(config.part_label_font_family, label, font_size) * bold_ratio
        + 2.0 * font_size * PART_LABEL_GAP_RATIO
}
