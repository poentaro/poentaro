//! Lyric-side click-target computation, split out of `click_targets.rs` to
//! keep that file under the max file-length cap. Every `Lyric*` click target
//! (syllable and verse-label alike) is computed here.

use crate::compiler::types::{ElementContent, LyricLink, MeasureBlock, MeasureRow};
use crate::grid_layout::layout::{
    block_column_width, is_lyric_row, sings_along_to, SystemBands, LABEL_COLS, MUSIC_START_COL,
};
use crate::grid_layout::playback_cursor::block_has_bar_line;
use crate::grid_layout::system_walk::for_each_system;
use crate::grid_layout::types::{GridElement, Header, LyricClickTarget, LyricLabelClickTarget};
use std::collections::HashMap;

/// One absolute row index per entry in `first.rows`, `Some` only for entries
/// that are a lyric row (`is_lyric_row`) — `None` for note rows. Mirrors
/// `note_row_spans`'s cursor walk exactly (same sub-row counts, same
/// verse-absorption order), but records each verse row's own single row
/// index instead of merging it into its note row's combined span, since a
/// lyric syllable's click target needs to sit on exactly the one row its
/// text is drawn on.
fn lyric_row_absolute_indices(
    lyric_links: &[LyricLink],
    system: &[MeasureBlock],
    row_offset: usize,
    bands: &SystemBands,
) -> Vec<Option<usize>> {
    let Some(first) = system.first() else {
        return Vec::new();
    };
    let mut cursor = row_offset;
    let mut result: Vec<Option<usize>> = Vec::with_capacity(first.rows.len());
    let mut idx = 0;
    while let Some(part_template) = first.rows.get(idx) {
        if is_lyric_row(part_template) {
            result.push(Some(cursor));
            cursor += 1;
            idx += 1;
            continue;
        }
        let sub_count = bands.sub_row_count(idx, part_template);
        result.push(None);
        cursor += sub_count;
        let mut verse_end = idx + 1;
        while first
            .rows
            .get(verse_end)
            .is_some_and(|verse_row| sings_along_to(lyric_links, verse_row, part_template))
        {
            result.push(Some(cursor));
            cursor += 1;
            verse_end += 1;
        }
        idx = verse_end;
    }
    result
}

/// Per-`(block, part_row)` position shared by every syllable target emitted
/// from that row — bundled to keep [`push_lyric_click_targets_for_row`]
/// under the max-arguments lint.
struct LyricRowPosition<'a> {
    part_row: &'a MeasureRow,
    row_idx: usize,
    block_idx: usize,
    last_block_idx: usize,
    col_offset: u32,
    col_w: u32,
    has_bar_line: bool,
}

/// Partitions a measure with lyrics into one target per visible syllable.
fn push_lyric_click_targets_for_row(
    pos: &LyricRowPosition<'_>,
    page_idx: usize,
    results: &mut Vec<(usize, LyricClickTarget)>,
) {
    let syllables = pos
        .part_row
        .elements
        .iter()
        .filter_map(|el| match &el.content {
            ElementContent::Lyric { text, note_id, .. } if !text.is_empty() => {
                Some((el.column, *note_id))
            }
            _ => None,
        });
    let measure_start = if pos.block_idx == 0 {
        LABEL_COLS as f32
    } else {
        pos.col_offset as f32 - 0.5
    };
    let measure_end = (pos.col_offset + pos.col_w) as f32
        - if pos.has_bar_line && pos.block_idx != pos.last_block_idx {
            0.5
        } else {
            0.0
        };

    let mut syllables = syllables.peekable();
    let mut column_start = measure_start;
    while let Some((_, note_id)) = syllables.next() {
        let column_end = syllables.peek().map_or(measure_end, |(next_column, _)| {
            (pos.col_offset + *next_column) as f32
        });
        results.push((
            page_idx,
            LyricClickTarget {
                row: pos.row_idx,
                column_start,
                column_end,
                source_part_index: pos.part_row.source_part_index,
                note_id,
            },
        ));
        column_start = column_end;
    }
}

/// One target per visible lyric syllable, keyed by page index. Adjacent
/// targets meet at the next syllable's column, spanning any slur continuations,
/// rests, or empty lyric slots in between. The outer targets meet the bar lines.
pub(crate) fn compute_all_lyric_click_targets(
    lyric_links: &[LyricLink],
    page_systems: &[Vec<Vec<MeasureBlock>>],
    tuplet_bracket_map: &HashMap<(usize, usize), Vec<GridElement>>,
    header: &Header,
    base: f32,
    hide_system_dividers: bool,
) -> Vec<(usize, LyricClickTarget)> {
    let mut results: Vec<(usize, LyricClickTarget)> = Vec::new();

    for_each_system(
        page_systems,
        tuplet_bracket_map,
        header,
        base,
        hide_system_dividers,
        |page_idx, system, row_offset, bands, _musical_row_count| {
            let row_indices = lyric_row_absolute_indices(lyric_links, system, row_offset, bands);

            let last_block_idx = system.len().saturating_sub(1);
            let mut col_offset: u32 = MUSIC_START_COL;
            for (block_idx, block) in system.iter().enumerate() {
                let col_w = block_column_width(block);
                let has_bar_line = block_has_bar_line(block);
                for (part_idx, row_idx) in row_indices.iter().enumerate() {
                    let Some(row_idx) = row_idx else {
                        continue;
                    };
                    let Some(part_row) = block.rows.get(part_idx) else {
                        continue;
                    };
                    push_lyric_click_targets_for_row(
                        &LyricRowPosition {
                            part_row,
                            row_idx: *row_idx,
                            block_idx,
                            last_block_idx,
                            col_offset,
                            col_w,
                            has_bar_line,
                        },
                        page_idx,
                        &mut results,
                    );
                }
                col_offset += col_w;
            }
        },
    );
    results
}

/// One [`LyricLabelClickTarget`] per verse row's `RowLabel` in every system,
/// keyed by page index like `compute_all_part_label_click_targets` — the
/// lyric-side mirror of that function, reusing `lyric_row_absolute_indices`
/// (the same per-verse-row index walk `compute_all_lyric_click_targets`
/// uses) instead of `note_row_spans`.
pub(crate) fn compute_all_lyric_label_click_targets(
    lyric_links: &[LyricLink],
    page_systems: &[Vec<Vec<MeasureBlock>>],
    tuplet_bracket_map: &HashMap<(usize, usize), Vec<GridElement>>,
    header: &Header,
    base: f32,
    hide_system_dividers: bool,
) -> Vec<(usize, LyricLabelClickTarget)> {
    let mut global_measure_index: usize = 0;
    let mut results: Vec<(usize, LyricLabelClickTarget)> = Vec::new();

    for_each_system(
        page_systems,
        tuplet_bracket_map,
        header,
        base,
        hide_system_dividers,
        |page_idx, system, row_offset, bands, _musical_row_count| {
            let row_indices = lyric_row_absolute_indices(lyric_links, system, row_offset, bands);

            let measure_index_start = global_measure_index;
            for block in system {
                global_measure_index += block.represents_measures;
            }
            let measure_index_end = global_measure_index.saturating_sub(1);

            let Some(first) = system.first() else {
                return;
            };
            for (part_idx, row_idx) in row_indices.iter().enumerate() {
                let Some(row_idx) = row_idx else {
                    continue;
                };
                let Some(part_template) = first.rows.get(part_idx) else {
                    continue;
                };
                if part_template.label.is_empty() {
                    continue;
                }
                results.push((
                    page_idx,
                    LyricLabelClickTarget {
                        row: *row_idx,
                        source_part_index: part_template.source_part_index,
                        measure_index_start,
                        measure_index_end,
                    },
                ));
            }
        },
    );
    results
}
