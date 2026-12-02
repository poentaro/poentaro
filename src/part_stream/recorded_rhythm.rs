use crate::source_edit::{ByteRange, RecordedRhythmEvent, RecordedRhythmEventKind};
use itertools::Itertools;

pub struct RecordedRhythmTake {
    pub source: String,
    pub onsets: Vec<Vec<ByteRange>>,
    pub playback: RhythmPlayback,
}

pub struct RhythmPlayback {
    pub onsets_seconds: Vec<f64>,
    pub duration_seconds: f64,
}

impl RecordedRhythmTake {
    /// Engrave captured onsets at a guide pitch so consecutive attacks stay
    /// visible even when the written version is an all-rest part.
    pub fn preview(
        &self,
        part: &str,
        first_measure: usize,
        last_measure: usize,
    ) -> Option<Vec<crate::renderer::new_types::SvgDocument>> {
        let mut source = self.source.clone();
        for fragments in self.onsets.iter().rev() {
            for (index, range) in fragments.iter().enumerate().rev() {
                let start = range.start_byte as usize;
                let end = range.end_byte as usize;
                let rest = self.source.get(start..end)?;
                let (head, extension) = rest.split_once(' ').unwrap_or((rest, ""));
                let suffix = head.strip_prefix('0')?;
                let tie = if index + 1 < fragments.len() { "~" } else { "" };
                let continuation = if extension.is_empty() { "" } else { " " };
                source.replace_range(
                    start..end,
                    &format!("1{suffix}{tie}{continuation}{extension}"),
                );
            }
        }
        let score = crate::compile(&source, "rhythm-preview.poentaro", &[]).ok()?;
        let mut range =
            crate::midi::build_measure_range_score(&score, first_measure, last_measure)?;
        crate::filters::apply_track_filter(&mut range, Some(&[part.to_owned()]));
        crate::document_render::render_rhythm_preview(&mut range).ok()
    }
}

pub(super) struct RhythmClock(Vec<f64>);

impl RhythmClock {
    pub(super) fn new(
        source: &str,
        first_measure: usize,
        last_measure: usize,
        durations: &[u32],
    ) -> Option<Self> {
        let score = crate::compile(source, "input.poentaro", &[]).ok()?;
        let range = crate::midi::build_measure_range_score(&score, first_measure, last_measure)?;
        let timeline = crate::midi::PlaybackTimeline::new(&range.measures).ok()?;
        let boundaries = timeline
            .measure_start_ticks
            .iter()
            .copied()
            .tuple_windows()
            .zip(durations)
            .flat_map(|((start, end), &duration)| {
                (0..duration).map(move |offset| {
                    start
                        + ((u64::from(end - start) * u64::from(offset)) / u64::from(duration))
                            as u32
                })
            })
            .chain(timeline.measure_start_ticks.last().copied())
            .map(|tick| timeline.seconds_at(tick))
            .collect_vec();
        Some(Self(boundaries))
    }

    pub(super) fn score_onsets(&self, onsets: &[f64]) -> Vec<f64> {
        onsets
            .iter()
            .filter_map(|&onset| {
                let upper = self.0.partition_point(|&seconds| seconds <= onset);
                let lower = upper.checked_sub(1)?;
                let (start, end) = (*self.0.get(lower)?, *self.0.get(upper)?);
                Some(lower as f64 + (onset - start) / (end - start))
            })
            .collect()
    }

    pub(super) fn playback(&self, rhythm: &[Vec<RecordedRhythmEvent>]) -> Option<RhythmPlayback> {
        let mut onsets_seconds = Vec::new();
        let mut position = 0;
        for event in rhythm.iter().flatten() {
            if event.kind == RecordedRhythmEventKind::Onset {
                onsets_seconds.push(*self.0.get(position)?);
            }
            position += event.duration as usize;
        }
        Some(RhythmPlayback {
            onsets_seconds,
            duration_seconds: *self.0.last()?,
        })
    }
}
