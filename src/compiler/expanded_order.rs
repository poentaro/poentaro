use super::{
    compile_measure, compile_order::compile_in_order, CompileResult, MeasureSource, PartCrossState,
};
use crate::ast::grouped::{MultiPartMeasure, Score};
use crate::midi::ExpandedMeasureOrigin;

pub(super) struct ExpandedOrder<'a> {
    origins: &'a [ExpandedMeasureOrigin],
    note_states: Vec<Vec<NoteState>>,
}

#[derive(Clone, Copy)]
struct NoteState {
    next_note_id: usize,
    tie_note_id: Option<usize>,
}

pub(crate) fn compile_expanded(
    written: &Score,
    expanded: &Score,
    origins: &[ExpandedMeasureOrigin],
) -> CompileResult {
    let mut cross_states = Vec::new();
    let note_states = written
        .measures
        .iter()
        .enumerate()
        .map(|(index, measure)| {
            cross_states.resize_with(measure.parts.len(), PartCrossState::new);
            let states = cross_states
                .iter()
                .map(|state| NoteState {
                    next_note_id: state.next_note_id,
                    tie_note_id: state.prev_tie_note_id,
                })
                .collect();
            compile_measure(
                measure,
                index,
                &mut cross_states,
                &mut Vec::new(),
                &mut Vec::new(),
                MeasureSource::default(),
            );
            states
        })
        .collect();
    compile_in_order(
        expanded,
        Some(&ExpandedOrder {
            origins,
            note_states,
        }),
        true,
    )
}

impl ExpandedOrder<'_> {
    pub(super) fn sequence_entry(&self, index: usize) -> Option<usize> {
        self.origins.get(index)?.sequence_entry_index
    }

    pub(super) fn prepare_measure(
        &self,
        measure: &MultiPartMeasure,
        index: usize,
        states: &mut Vec<PartCrossState>,
    ) -> Option<MeasureSource<'_>> {
        let origin = self.origins.get(index)?;
        let written = self.note_states.get(origin.written_measure_index)?;

        // A jump in written order starts fresh for arc geometry, so an arc
        // left open never lands on a note it doesn't continue into. A section
        // that follows on from the previous one as written keeps its open
        // ties and slurs. Event IDs still follow the written score, even when
        // a different line is played.
        let follows_on = index
            .checked_sub(1)
            .and_then(|previous| self.origins.get(previous))
            .is_some_and(|previous| {
                previous.written_measure_index + 1 == origin.written_measure_index
            });
        if !follows_on {
            states.clear();
        }
        states.resize_with(measure.parts.len(), PartCrossState::new);
        for (state, &part) in states.iter_mut().zip(&origin.part_written_indices) {
            if let Some(written) = written.get(part) {
                state.next_note_id = written.next_note_id;
                state.prev_tie_note_id = written.tie_note_id;
            }
        }
        Some(MeasureSource {
            part_indices: Some(&origin.part_written_indices),
            sequence_entry_index: origin.sequence_entry_index,
            ..MeasureSource::default()
        })
    }
}
