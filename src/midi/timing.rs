use crate::ast::grouped::{MultiPartMeasure, Score};
use crate::error::IrrecoverableError;

use super::{fermata::FermataHolds, write_score_events, RawKind, TPQ};

pub use super::timing_range::build_measure_range_score;

pub use super::timing_note_timings::{
    note_timings_seconds, note_timings_seconds_for_literal_range, note_timings_seconds_for_range,
    NoteTiming,
};

/// Converts written ticks to playback seconds, including tempo and fermata holds.
pub(crate) struct PlaybackTimeline {
    pub(crate) measure_start_ticks: Vec<u32>,
    tempo_changes: Vec<(u32, u32)>,
    holds: FermataHolds,
}

impl PlaybackTimeline {
    pub(crate) fn new(measures: &[MultiPartMeasure]) -> Result<Self, IrrecoverableError> {
        let mut raw = Vec::new();
        let channels = super::build_part_channel_assignments(measures);
        let measure_start_ticks = write_score_events(measures, 0, &mut raw, &channels)?;
        let holds = FermataHolds::new(measures, &measure_start_ticks);
        let tempo_changes = raw
            .iter()
            .filter_map(|event| match event.kind {
                RawKind::Tempo(micros) => Some((holds.playback_tick(event.tick), micros)),
                _ => None,
            })
            .collect();
        Ok(Self {
            measure_start_ticks,
            tempo_changes,
            holds,
        })
    }

    pub(crate) fn seconds_at(&self, written_tick: u32) -> f64 {
        ticks_to_seconds(
            self.holds.playback_tick(written_tick),
            &self.tempo_changes,
            TPQ,
        )
    }

    /// How long `ticks` last at the tempo in effect at `written_tick`,
    /// leaving out any fermata hold.
    #[cfg(feature = "wav")]
    pub(super) fn seconds_of_ticks_at(&self, written_tick: u32, ticks: u32) -> f64 {
        let tick = self.holds.playback_tick(written_tick);
        let micros_per_beat = self
            .tempo_changes
            .iter()
            .take_while(|&&(change_tick, _)| change_tick <= tick)
            .last()
            .map_or(super::DEFAULT_MICROS_PER_BEAT, |&(_, micros)| micros);
        ticks_duration_seconds(ticks, TPQ, micros_per_beat)
    }
}

/// Return the elapsed-seconds offset of each measure boundary in `score`,
/// accounting for BPM changes. Length is `score.measures.len() + 1`: the
/// last entry is the total duration of the whole score.
pub fn measure_start_times_seconds(score: &Score) -> Result<Vec<f64>, IrrecoverableError> {
    let timeline = PlaybackTimeline::new(&score.measures)?;
    Ok(timeline
        .measure_start_ticks
        .iter()
        .map(|&tick| timeline.seconds_at(tick))
        .collect())
}

/// Convert an absolute MIDI tick into elapsed seconds from the start of the
/// track, walking through `tempo_changes` (ticks per quarter note assumed
/// constant, tempo assumed to only change at the given tick offsets, sorted
/// ascending). Defaults to 120 BPM (500,000 µs/beat) before the first change,
/// matching the MIDI spec default used when no tempo event is present.
pub(super) fn ticks_to_seconds(tick: u32, tempo_changes: &[(u32, u32)], tpq: u16) -> f64 {
    let mut elapsed_seconds = 0.0f64;
    let mut last_tick = 0u32;
    let mut micros_per_beat = super::DEFAULT_MICROS_PER_BEAT;
    for &(change_tick, micros) in tempo_changes {
        if change_tick >= tick {
            break;
        }
        elapsed_seconds += ticks_duration_seconds(change_tick - last_tick, tpq, micros_per_beat);
        last_tick = change_tick;
        micros_per_beat = micros;
    }
    elapsed_seconds += ticks_duration_seconds(tick - last_tick, tpq, micros_per_beat);
    elapsed_seconds
}

fn ticks_duration_seconds(ticks: u32, tpq: u16, micros_per_beat: u32) -> f64 {
    (ticks as f64 * micros_per_beat as f64) / (tpq as f64 * 1_000_000.0)
}
