use super::{
    build_written_note_id_lookup, measure_timing_context, new_part_timing_cursors,
    record_measure_note_timings, written_measure_to_block, written_origins, NoteTiming,
    PlaybackTimeline, Score,
};

/// Gives each rendered slice of a tied rhythm its own cursor, so playback
/// can follow the tie across a system break. Merged rests still share one cursor.
pub(crate) fn rhythm_preview_cursors(
    score: &Score,
    blocks: &[crate::compiler::MeasureBlock],
    timeline: &PlaybackTimeline,
    pages: &mut [crate::grid_layout::types::GridPage],
    latest_onset: &mut Option<crate::note_spans::NoteSourceSpan>,
) -> Vec<NoteTiming> {
    use std::collections::HashMap;

    let note_ids = build_written_note_id_lookup(score);
    let blocks_by_measure = written_measure_to_block(blocks);
    let origins = written_origins(score, 0);
    let mut cursors = new_part_timing_cursors(score);
    let mut spans = Vec::new();
    let mut blocks_by_span = Vec::new();
    for ((measure, origin), ticks) in score
        .measures
        .iter()
        .zip(&origins)
        .zip(timeline.measure_start_ticks.windows(2))
    {
        let Some(ctx) =
            measure_timing_context(ticks, origin, &blocks_by_measure, blocks, &note_ids)
        else {
            continue;
        };
        let block_index = ctx.block_index;
        for cursor in &mut cursors {
            cursor.open_tie = None;
        }
        record_measure_note_timings(measure, ctx, &mut cursors, &mut spans);
        blocks_by_span.resize(spans.len(), block_index);
    }

    let mut span_by_target: HashMap<_, _> = spans
        .into_iter()
        .zip(blocks_by_span)
        .map(|((part, note, start, end), block)| ((block, part, note), (start, end)))
        .collect();
    let latest_target = latest_onset.as_ref().and_then(|onset| {
        Some((
            *blocks_by_measure.get(onset.measure_index)?,
            onset.source_part_index,
            onset.note_id,
        ))
    });

    pages
        .iter_mut()
        .flat_map(|page| &mut page.playback_cursor_targets)
        .enumerate()
        .filter_map(|(id, target)| {
            let old_id = std::mem::replace(&mut target.note_id, id);
            let block = *blocks_by_measure.get(target.measure_index)?;
            let key = (block, target.source_part_index, old_id);
            if latest_target == Some(key) {
                if let Some(onset) = latest_onset {
                    onset.note_id = id;
                }
            }
            let (start, end) = span_by_target.remove(&key)?;
            Some(NoteTiming {
                sequence_entry_index: None,
                measure_index: target.measure_index,
                source_part_index: target.source_part_index,
                note_id: id,
                start_s: timeline.seconds_at(start),
                end_s: timeline.seconds_at(end),
            })
        })
        .collect()
}
