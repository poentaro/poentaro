use std::collections::BTreeMap;

use crate::ast::grouped::{MultiPartMeasure, NoteEvent};

use super::{duration_to_ticks, is_melodic, parts_matching, TPQ};

/// A pause belongs to the whole ensemble at the marked event's written end.
pub(super) struct FermataHolds(Vec<(u32, u32)>);

impl FermataHolds {
    pub(super) fn new(measures: &[MultiPartMeasure], starts: &[u32]) -> Self {
        let mut holds = BTreeMap::<u32, u32>::new();
        for (measure, &start) in measures.iter().zip(starts) {
            for part in parts_matching(measure, is_melodic) {
                let mut end = start;
                for event in &part.notes.events {
                    end += duration_to_ticks(event.duration(), part.resolution_multiplier);
                    let beats = match event {
                        NoteEvent::Note(note) => note.fermata,
                        NoteEvent::Rest(rest) => rest.fermata,
                        _ => None,
                    };
                    if let Some(beats) = beats.filter(|&beats| beats > 0) {
                        let ticks = u32::from(beats) * u32::from(TPQ);
                        holds
                            .entry(end)
                            .and_modify(|hold| *hold = (*hold).max(ticks))
                            .or_insert(ticks);
                    }
                }
            }
        }
        Self(
            holds
                .into_iter()
                .scan(0u32, |total, (tick, hold)| {
                    *total = total.saturating_add(hold);
                    Some((tick, *total))
                })
                .collect(),
        )
    }

    pub(super) fn playback_tick(&self, tick: u32) -> u32 {
        let index = self.0.partition_point(|&(end, _)| end <= tick);
        let delay = index
            .checked_sub(1)
            .and_then(|last| self.0.get(last))
            .map_or(0, |&(_, delay)| delay);
        tick.saturating_add(delay)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
