//! The fewest frames a video needs. Nothing moves between notes, so a frame
//! on each note that lights up or goes out is enough.

use itertools::Itertools;

/// What a score gets when no lower rate lands on all its notes, such as one
/// whose tempo changes.
pub(super) const MAX_FRAMES_PER_SECOND: f64 = 30.0;

const MIN_FRAMES_PER_SECOND: f64 = 1.0;

/// How far from a frame a note may be. Too little to see or hear.
const TOLERANCE_S: f64 = 0.01;

/// The lowest rate with a frame at each of `change_times_s`. It's a whole
/// number of frames per second, or per beat of one of `beats_s`.
pub(super) fn lowest_frame_rate(change_times_s: &[f64], beats_s: &[f64]) -> f64 {
    std::iter::once(1.0)
        .chain(beats_s.iter().map(|beat_s| 1.0 / beat_s))
        .flat_map(|unit| {
            (1..)
                .map(move |multiple| f64::from(multiple) * unit)
                .take_while(|&rate| rate < MAX_FRAMES_PER_SECOND)
        })
        .filter(|&rate| rate >= MIN_FRAMES_PER_SECOND)
        .sorted_by(f64::total_cmp)
        .find(|rate| {
            change_times_s
                .iter()
                .all(|time| ((time * rate).round() / rate - time).abs() <= TOLERANCE_S)
        })
        .unwrap_or(MAX_FRAMES_PER_SECOND)
}
