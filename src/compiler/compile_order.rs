use super::{
    compile_measure, expanded_order::ExpandedOrder, lyric_links, rest_runs::merge_rest_runs,
    CompileResult, MeasureBlock, MeasureSource, PartCrossState, SlurSpan, TupletSpan,
};
use crate::ast::grouped::Score;

pub fn compile(score: &Score) -> CompileResult {
    compile_in_order(score, None, true)
}

pub(crate) fn compile_for_pitch_input(score: &Score) -> CompileResult {
    compile_in_order(score, None, false)
}

pub(super) fn compile_in_order(
    score: &Score,
    order: Option<&ExpandedOrder<'_>>,
    merge_rests: bool,
) -> CompileResult {
    let max_parts = score
        .measures
        .iter()
        .map(|m| m.parts.len())
        .max()
        .unwrap_or(0);
    let mut cross_states: Vec<PartCrossState> =
        (0..max_parts).map(|_| PartCrossState::new()).collect();

    let mut slur_spans: Vec<SlurSpan> = Vec::new();
    let mut tuplet_spans: Vec<TupletSpan> = Vec::new();
    let mut blocks: Vec<MeasureBlock> = score
        .measures
        .iter()
        .enumerate()
        .map(|(measure_index, measure)| {
            let source = order
                .and_then(|order| order.prepare_measure(measure, measure_index, &mut cross_states))
                .unwrap_or_default();
            compile_measure(
                measure,
                measure_index,
                &mut cross_states,
                &mut slur_spans,
                &mut tuplet_spans,
                MeasureSource {
                    show_pinyin: score.metadata.show_pinyin,
                    ..source
                },
            )
        })
        .collect();

    super::lyric_playback::link_slurred_lyrics(&mut blocks, &slur_spans, order);
    super::renumber_measures(&mut blocks, score.first_measure_number - 1);

    if !merge_rests {
        return CompileResult {
            lyric_links: lyric_links(score),
            blocks,
            slur_spans,
            tuplet_spans,
        };
    }
    let (blocks, measure_to_block) = merge_rest_runs(&score.measures, blocks);
    for span in &mut slur_spans {
        let (Some(&from), Some(&to)) = (
            measure_to_block.get(span.from_measure),
            measure_to_block.get(span.to_measure),
        ) else {
            continue;
        };
        span.from_measure = from;
        span.to_measure = to;
    }
    for span in &mut tuplet_spans {
        let Some(&mapped) = measure_to_block.get(span.measure_index) else {
            continue;
        };
        span.measure_index = mapped;
    }

    CompileResult {
        lyric_links: lyric_links(score),
        blocks,
        slur_spans,
        tuplet_spans,
    }
}
