//! The dotted extender line of a gradual tempo change (`tempo=rit:80/8...`)
//! on a system's directive row.

use super::{directive_line_rod_width, directive_line_should_emit};
use crate::ast::grouped::TempoExtender;
use crate::compiler::types::{Decoration, MeasureBlock};
use crate::grid_layout::layout::{block_column_width, LABEL_COLS};
use crate::grid_layout::types::{GridContent, GridElement, HAlign, VAlign};
use crate::render_config::RenderConfig;

/// One element per unbroken run of extender inside `system`: a run starts
/// after its measure's directive line (the marking, or the bar number when it
/// wraps to a new system) and ends at
/// the bar line or at the note where the change ends.
pub(super) fn tempo_extender_elements(
    system: &[MeasureBlock],
    config: &RenderConfig,
) -> Vec<GridElement> {
    let mut elements: Vec<GridElement> = Vec::new();
    let mut leading_barline_col = LABEL_COLS;
    for (index, block) in system.iter().enumerate() {
        let width = block_column_width(block);
        let barline_col = leading_barline_col + width;
        if let Some(
            dec @ Decoration::DirectiveLine {
                tempo_extender: Some(extender),
                ..
            },
        ) = block.decorations.first()
        {
            let end_col = extender_end_column(extender, leading_barline_col, width);
            let continues_previous = !extender.starts_with_marking
                && elements.last_mut().is_some_and(|previous| {
                    extend_run(previous, leading_barline_col, end_col, extender)
                });
            if !continues_previous {
                let marking_width = directive_line_rod_width(
                    dec,
                    config.measure_number_font_size as f32,
                    config.section_label_font_size as f32,
                    config.section_label_bold,
                    directive_line_should_emit(index, dec),
                );
                elements.push(GridElement {
                    column: leading_barline_col,
                    column_span: end_col - leading_barline_col + 1,
                    halign: HAlign::Start,
                    valign: VAlign::Bottom,
                    content: GridContent::TempoExtender {
                        marking_width,
                        ends_at_note: extender.end_fraction.is_some(),
                    },
                });
            }
        }
        leading_barline_col = barline_col;
    }
    elements
}

/// The grid column the line stops at: the bar line, or the column of the
/// time the change ends at. A measure's columns are evenly spaced in time
/// from its first note column to its bar line column.
fn extender_end_column(extender: &TempoExtender, leading_barline_col: u32, width: u32) -> u32 {
    let first_col = leading_barline_col + 1;
    let barline_col = first_col + width - 1;
    extender.end_fraction.map_or(barline_col, |fraction| {
        first_col + (fraction * f64::from(width - 1)).round() as u32
    })
}

/// Grows `previous` over the next measure when it ran up to that measure's
/// leading bar line.
fn extend_run(
    previous: &mut GridElement,
    leading_barline_col: u32,
    end_col: u32,
    extender: &TempoExtender,
) -> bool {
    let GridContent::TempoExtender { ends_at_note, .. } = &mut previous.content else {
        return false;
    };
    if *ends_at_note || previous.column + previous.column_span - 1 != leading_barline_col {
        return false;
    }
    previous.column_span = end_col - previous.column + 1;
    *ends_at_note = extender.end_fraction.is_some();
    true
}
