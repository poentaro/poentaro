use crate::compiler::types::{ElementContent, MeasureRow};
use crate::grid_layout::layout::MUSIC_START_COL;
use crate::grid_layout::types::{GridContent, GridElement, GridRow, HAlign, VAlign};

pub(super) fn add_part_marks(row: &MeasureRow, offset: u32, width: u32, sub_rows: &mut [GridRow]) {
    let Some(band) = sub_rows.first_mut() else {
        return;
    };
    let first = MUSIC_START_COL + offset;
    let barline = first + width - 1;
    let part_end = row.elements.last().map_or(0, |element| element.column);
    for element in row.elements.iter().filter_map(|element| {
        let (start, end, content) = match element.content {
            ElementContent::Breath => {
                let column = first + element.column;
                (column, column, GridContent::Breath)
            }
            ElementContent::DynamicLevel(level) => {
                let column = first + element.column;
                (column, column, GridContent::DynamicLevel(level))
            }
            ElementContent::Hairpin(segment) => {
                let start = segment.from.map_or(first - 1, |from| first + from);
                let end = segment
                    .to
                    .filter(|&to| to != part_end)
                    .map_or(barline, |to| first + to);
                (
                    start,
                    end,
                    GridContent::Hairpin {
                        start_at_barline: segment.from.is_none(),
                        end_at_barline: segment.to.is_none_or(|to| to == part_end),
                        start_opening: segment.start_opening,
                        end_opening: segment.end_opening,
                    },
                )
            }
            _ => return None,
        };
        Some(GridElement {
            column: start,
            column_span: end.saturating_sub(start) + 1,
            halign: HAlign::Center,
            valign: VAlign::Center,
            content,
        })
    }) {
        if !extend_hairpin(band, &element) {
            band.elements.push(element);
        }
    }
}

// Adjacent measures inside one system share a single straight wedge.
fn extend_hairpin(band: &mut GridRow, next: &GridElement) -> bool {
    let GridContent::Hairpin {
        start_at_barline: true,
        end_at_barline,
        end_opening,
        ..
    } = next.content
    else {
        return false;
    };
    let Some(previous) = band
        .elements
        .iter_mut()
        .rev()
        .find(|element| matches!(element.content, GridContent::Hairpin { .. }))
    else {
        return false;
    };
    let GridContent::Hairpin {
        end_at_barline: previous_at_barline,
        end_opening: previous_opening,
        ..
    } = &mut previous.content
    else {
        return false;
    };
    if !*previous_at_barline || previous.column + previous.column_span - 1 != next.column {
        return false;
    }
    previous.column_span += next.column_span - 1;
    *previous_at_barline = end_at_barline;
    *previous_opening = end_opening;
    true
}
