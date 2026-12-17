//! Sizes a system's part-label column to the labels it draws: as narrow as
//! its widest label allows, so the system's music gets the rest of the line.

use crate::compiler::types::MeasureBlock;
use crate::font_metrics::{text_width_for_family, SYNTHETIC_BOLD_WIDTH_RATIO};
use crate::render_config::RenderConfig;

/// Space on each side of the widest label, as a ratio of the label's font
/// size.
const PART_LABEL_GAP_RATIO: f32 = 0.25;

/// The width of `system`'s part-label column. A row's label comes from its
/// system's first measure (see `expand::expand_note_part`).
pub(crate) fn part_label_width_pt(system: &[MeasureBlock], config: &RenderConfig) -> f32 {
    system
        .first()
        .iter()
        .flat_map(|block| &block.rows)
        .map(|row| label_column_width_pt(&row.label, config))
        .fold(0.0, f32::max)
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
