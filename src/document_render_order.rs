use crate::ast::grouped::Score;
use crate::error::IrrecoverableError;
use crate::grid_layout::MeasureRange;
use crate::midi::ExpandedMeasureOrigin;
use crate::renderer::new_types::{SvgElement, SvgKind, Tag};

/// The order in which the preview lays out the score.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScoreOrder {
    #[default]
    Written,
    Expanded,
}

pub(super) struct ExpandedScore {
    pub(super) score: Score,
    pub(super) origins: Vec<ExpandedMeasureOrigin>,
}

impl ScoreOrder {
    pub(super) fn expand(
        self,
        written: &Score,
    ) -> Result<Option<ExpandedScore>, IrrecoverableError> {
        if self == Self::Written || written.sequence.is_none() {
            return Ok(None);
        }
        let (mut score, mut origins) = crate::midi::expand_navigation_with_note_positions(written)?;
        let mut written_time = None;
        let written_times: Vec<_> = written
            .measures
            .iter()
            .map(|measure| {
                if let Some(time) = &measure.time_signature {
                    written_time = Some(time.clone());
                }
                written_time.clone()
            })
            .collect();
        let (mut time, mut bpm, mut key) = (None, None, None);
        // A directive is drawn only where it changes, so a section the
        // sequence returns to doesn't restate an unchanged key, tempo or
        // time; its wide directive line would claim a system of its own.
        for (measure, origin) in score.measures.iter_mut().zip(&mut origins) {
            // The selected alternative already occupies the base part's row.
            (measure.parts, origin.part_written_indices) = std::mem::take(&mut measure.parts)
                .into_iter()
                .zip(std::mem::take(&mut origin.part_written_indices))
                .filter(|(row, _)| !row.is_alternative_line())
                .unzip();
            let next_time = written_times
                .get(origin.written_measure_index)
                .cloned()
                .flatten();
            measure.time_signature = (time != next_time).then(|| next_time.clone()).flatten();
            time = next_time;
            if measure.bpm == bpm {
                measure.bpm = None;
            } else if measure.bpm.is_some() {
                bpm = measure.bpm;
            }
            if measure.key == key {
                measure.key = None;
            } else if measure.key.is_some() {
                key.clone_from(&measure.key);
            }
        }
        Ok(Some(ExpandedScore { score, origins }))
    }
}

impl ExpandedScore {
    fn written_index(&self, expanded_index: usize) -> usize {
        self.origins
            .get(expanded_index)
            .map_or(expanded_index, |origin| origin.written_measure_index)
    }

    fn entry_index(&self, expanded_index: usize) -> Option<usize> {
        self.origins.get(expanded_index)?.sequence_entry_index
    }

    pub(super) fn highlight_ranges(
        &self,
        ranges: &[MeasureRange],
        sequence_entries: Option<&[std::ops::RangeInclusive<usize>]>,
    ) -> Vec<MeasureRange> {
        use itertools::Itertools;

        self.origins
            .iter()
            .enumerate()
            .chunk_by(|(_, origin)| {
                if let Some(entries) = sequence_entries {
                    return origin
                        .sequence_entry_index
                        .is_some_and(|index| entries.iter().any(|range| range.contains(&index)));
                }
                let index = origin.written_measure_index;
                ranges
                    .iter()
                    .any(|range| (range.start..=range.end).contains(&index))
            })
            .into_iter()
            .filter_map(|(selected, mut group)| {
                if !selected {
                    return None;
                }
                let (start, _) = group.next()?;
                let end = group.last().map_or(start, |(index, _)| index);
                Some(MeasureRange { start, end })
            })
            .collect()
    }

    pub(super) fn remap_tags(&self, elements: &mut [SvgElement]) {
        for element in elements {
            let SvgKind::Group { tag, children } = &mut element.kind else {
                continue;
            };
            match tag {
                Some(
                    Tag::Measure {
                        index,
                        end,
                        sequence_entry_index,
                    }
                    | Tag::BarNumber {
                        index,
                        end,
                        sequence_entry_index,
                    },
                ) => {
                    *sequence_entry_index = self.entry_index(*index);
                    *index = self.written_index(*index);
                    *end = self.written_index(*end);
                }
                Some(Tag::SectionLabel {
                    measure_index,
                    sequence_entry_index,
                    ..
                }) => {
                    *sequence_entry_index = measure_index.and_then(|index| self.entry_index(index));
                }
                Some(
                    Tag::PartLabel {
                        measure_index_start,
                        measure_index_end,
                        sequence_entry_index_start,
                        sequence_entry_index_end,
                        ..
                    }
                    | Tag::LyricLabel {
                        measure_index_start,
                        measure_index_end,
                        sequence_entry_index_start,
                        sequence_entry_index_end,
                        ..
                    },
                ) => {
                    *sequence_entry_index_start = self.entry_index(*measure_index_start);
                    *sequence_entry_index_end = self.entry_index(*measure_index_end);
                    *measure_index_start = self.written_index(*measure_index_start);
                    *measure_index_end = self.written_index(*measure_index_end);
                }
                Some(Tag::BarLine {
                    measure_index_next,
                    measure_index_prev,
                    sequence_entry_index,
                }) => {
                    *sequence_entry_index = measure_index_next
                        .or(*measure_index_prev)
                        .and_then(|index| self.entry_index(index));
                    *measure_index_next = measure_index_next.map(|index| self.written_index(index));
                    *measure_index_prev = measure_index_prev.map(|index| self.written_index(index));
                }
                _ => {}
            }
            self.remap_tags(children);
        }
    }

    pub(super) fn remap_staff_measures(&self, measures: &mut [crate::mei_export::StaffMeasure]) {
        for measure in measures {
            if let Some(origin) = self.origins.get(measure.measure_index) {
                measure.measure_index = origin.written_measure_index;
                measure.sequence_entry_index = origin.sequence_entry_index;
            }
        }
    }
}
