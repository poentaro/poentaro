//! When a play-along video counts the player in: at the start, and in place
//! of each stretch where none of the shown parts plays.

use itertools::Itertools;

use crate::ast::grouped::{Score, TimeSignature};
use crate::compiler::{compile, is_resting};
use crate::error::IrrecoverableError;
use crate::filters::apply_track_filter;

use super::metronome::beat_ticks;
use super::navigation::{expand_navigation, expand_navigation_with_note_positions};
use super::timing_note_timings::{collect_note_timings, visible_score};
use super::{NoteTiming, PlaybackTimeline};

/// The shortest stretch of resting measures a count-in replaces.
const MIN_REST_MEASURES: usize = 2;

/// The music from `from_s` to `to_s`, replaced by a count-in. The two are
/// equal where a count-in is added without replacing any music.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CountIn {
    pub(crate) from_s: f64,
    pub(crate) to_s: f64,
    /// One beat at the tempo of the measure the player comes in on.
    pub(crate) beat_s: f64,
}

/// A whole performance, in seconds of the music before any count-in.
pub(crate) struct PracticeTimeline {
    /// The performance that sounds, in playback order.
    pub(crate) heard: Score,
    /// When each shown note and rest plays.
    pub(crate) note_timings: Vec<NoteTiming>,
    pub(crate) count_ins: Vec<CountIn>,
    /// Where the shown parts finish, leaving out a closing stretch of rests.
    pub(crate) end_s: f64,
}

/// Consecutive resting measures, by playback position.
struct RestStretch {
    start: usize,
    /// The first measure after it.
    end: usize,
}

/// `shown_tracks` are the parts drawn and `heard_tracks` those that sound;
/// `None` is every part. The heard parts set the clock, since a fermata in
/// any of them holds them all.
pub(crate) fn practice_timeline(
    score: &Score,
    shown_tracks: Option<&[String]>,
    heard_tracks: Option<&[String]>,
) -> Result<PracticeTimeline, IrrecoverableError> {
    let shown = visible_score(score, shown_tracks);
    let (shown_playback, origins) = expand_navigation_with_note_positions(&shown)?;
    let mut heard = score.clone();
    apply_track_filter(&mut heard, heard_tracks);
    let heard = expand_navigation(&heard)?;
    let timeline = PlaybackTimeline::new(&heard.measures)?;
    let note_timings = collect_note_timings(
        &shown,
        &shown_playback,
        &origins,
        &timeline,
        &compile(&shown).blocks,
    );

    let measure_count = shown_playback.measures.len();
    let start_tick = |measure: usize| {
        timeline
            .measure_start_ticks
            .get(measure)
            .copied()
            .unwrap_or_default()
    };
    let start_s = |measure: usize| timeline.seconds_at(start_tick(measure));
    let count_in = |from: usize, to: usize| CountIn {
        from_s: start_s(from),
        to_s: start_s(to),
        beat_s: timeline.seconds_of_ticks_at(
            start_tick(to),
            beat_ticks(time_signature_at(&heard, to)) as u32,
        ),
    };

    let (closing, mut stretches): (Vec<RestStretch>, Vec<RestStretch>) =
        rest_stretches(&shown_playback)
            .into_iter()
            .partition(|stretch| stretch.end == measure_count);
    let opens_with_rests = stretches.first().is_some_and(|first| first.start == 0);
    if !opens_with_rests {
        stretches.insert(0, RestStretch { start: 0, end: 0 });
    }
    Ok(PracticeTimeline {
        count_ins: stretches
            .iter()
            .map(|stretch| count_in(stretch.start, stretch.end))
            .collect(),
        end_s: start_s(
            closing
                .first()
                .map_or(measure_count, |stretch| stretch.start),
        ),
        heard,
        note_timings,
    })
}

/// Empty when the score rests throughout, which leaves nothing to come in on.
fn rest_stretches(score: &Score) -> Vec<RestStretch> {
    let resting = score
        .measures
        .iter()
        .map(|measure| measure.parts.iter().all(is_resting))
        .collect_vec();
    if resting.iter().all(|&resting| resting) {
        return Vec::new();
    }
    resting
        .iter()
        .enumerate()
        .chunk_by(|(_, &resting)| resting)
        .into_iter()
        .filter(|(resting, _)| *resting)
        .filter_map(|(_, run)| {
            let positions = run.map(|(position, _)| position).collect_vec();
            Some(RestStretch {
                start: *positions.first()?,
                end: positions.last()? + 1,
            })
        })
        .filter(|stretch| stretch.end - stretch.start >= MIN_REST_MEASURES)
        .collect()
}

fn time_signature_at(score: &Score, measure: usize) -> Option<&TimeSignature> {
    score
        .measures
        .iter()
        .take(measure + 1)
        .rev()
        .find_map(|measure| measure.time_signature.as_ref())
}

#[cfg(test)]
#[path = "tests_practice_timeline.rs"]
mod tests;
