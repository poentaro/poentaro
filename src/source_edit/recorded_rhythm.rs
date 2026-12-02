//! Quantize recorded note onsets and segment them at written barlines.

use itertools::Itertools;

/// One event in a quantized rhythm. Durations use the score's quarter-beat
/// units (four per quarter note).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedRhythmEvent {
    pub duration: u32,
    pub kind: RecordedRhythmEventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordedRhythmEventKind {
    Silence,
    Onset,
    Continuation,
}

/// Converts onsets in score time to a list of events for each selected
/// measure. The grid restarts at each barline so that it also works after
/// an incomplete measure. A tap exactly on a quantized barline belongs to
/// the next measure. Taps rounded to the same grid point share one onset.
pub fn quantize_recorded_rhythm(
    measure_durations: &[u32],
    onsets: &[f64],
    grid: u32,
) -> Option<Vec<Vec<RecordedRhythmEvent>>> {
    if grid == 0 || measure_durations.is_empty() || measure_durations.contains(&0) {
        return None;
    }

    let mut boundaries = vec![0_u32];
    let mut start = 0_u32;
    for &duration in measure_durations {
        start = start.checked_add(duration)?;
        boundaries.push(start);
    }
    let end = *boundaries.last()?;
    let taps = onsets
        .iter()
        .copied()
        .filter(|&onset| onset >= 0.0 && onset < f64::from(end))
        .filter_map(|onset| {
            let measure = boundaries
                .partition_point(|&start| f64::from(start) <= onset)
                .checked_sub(1)?;
            let start = *boundaries.get(measure)?;
            let length = *measure_durations.get(measure)?;
            let offset = onset - f64::from(start);
            let lower = ((offset / f64::from(grid)).floor() as u32) * grid;
            let upper = lower.saturating_add(grid).min(length);
            let nearest = if offset - f64::from(lower) < f64::from(upper) - offset {
                lower
            } else {
                upper
            };
            Some(start + nearest)
        })
        .filter(|&onset| onset < end)
        .sorted_unstable()
        .dedup()
        .collect_vec();
    if taps.is_empty() {
        return None;
    }

    Some(
        boundaries
            .iter()
            .copied()
            .tuple_windows()
            .map(|(start, end)| {
                let first = taps.partition_point(|&tap| tap <= start);
                std::iter::once(start)
                    .chain(
                        taps.iter()
                            .copied()
                            .skip(first)
                            .take_while(|&tap| tap < end),
                    )
                    .chain(std::iter::once(end))
                    .tuple_windows()
                    .map(|(onset, next)| RecordedRhythmEvent {
                        duration: next - onset,
                        kind: match taps.binary_search(&onset) {
                            Ok(_) => RecordedRhythmEventKind::Onset,
                            Err(0) => RecordedRhythmEventKind::Silence,
                            Err(_) => RecordedRhythmEventKind::Continuation,
                        },
                    })
                    .collect()
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "recorded_rhythm_tests.rs"]
mod tests;
