use crate::ast::grouped::Score;
use crate::error::IrrecoverableError;

use super::{build_expanded, expand_navigation_with_origins, playback_measures};

/// Smallest position `>= min_pos` in `origins` whose value equals
/// `written_index`, i.e. the earliest playback position (at or after
/// `min_pos`) at which the given written measure is played.
pub fn earliest_playback_position(
    origins: &[usize],
    written_index: usize,
    min_pos: usize,
) -> Option<usize> {
    origins
        .iter()
        .enumerate()
        .skip(min_pos)
        .find(|(_, &origin)| origin == written_index)
        .map(|(pos, _)| pos)
}

/// Selects exact sequence occurrences, retaining their written indices and
/// sequence entry identities for playback cursor highlighting.
pub(in crate::midi) fn expand_for_sequence_entries(
    score: &Score,
    entries: &[std::ops::RangeInclusive<usize>],
) -> Option<(Score, Vec<super::ExpandedMeasureOrigin>, usize, usize)> {
    let spans = score.sequence.as_deref()?;
    if entries.is_empty()
        || entries
            .iter()
            .any(|range| range.is_empty() || *range.end() >= spans.len())
    {
        return None;
    }
    let mut playback = playback_measures(spans);
    let selected = |index| entries.iter().any(|range| range.contains(&index));
    let start = playback
        .iter()
        .position(|measure| selected(measure.sequence_entry_index))?;
    let end = playback
        .iter()
        .rposition(|measure| selected(measure.sequence_entry_index))?;
    let mut position = 0;
    let mut kept_end = end;
    // Keep measures before the clip so the range builder can recover its
    // initial playback context. Remove gaps between checked occurrences.
    playback.retain(|measure| {
        let keep = position < start || position > end || selected(measure.sequence_entry_index);
        position += 1;
        if !keep {
            kept_end -= 1;
        }
        keep
    });
    let (expanded, origins) = build_expanded(score, &playback);
    Some((expanded, origins, start, kept_end))
}

/// Maps a `start..=end` written range to a playback position range: maps
/// `start` to its earliest playback position at or after position 0.
///
/// - If `extend_to_last_occurrence` is `true`, `end` is mapped to its *last*
///   occurrence at or after `start`'s position — the final time `end` is
///   reached in the performance tail starting at `start`. This is what makes
///   "play written measure X through the last written measure" (the web
///   app's "play from current measure", which always passes the score's
///   literal last written measure as `end`) follow every repeat/jump instead
///   of stopping at `end`'s first occurrence.
/// - If `false`, `end` is mapped to its *earliest* occurrence at or after
///   `start`'s position, so that selecting an exact written range (e.g. the
///   web app's "play current measure", where `start == end`) plays only
///   that occurrence instead of overrunning into a later repeat pass.
/// - If `respect_sequence` is `false`, `sequence`
///   (including any `(-abbrev ...)` part omissions it applies to a given
///   occurrence) are ignored entirely: the range is returned unchanged
///   against the literal written score, so e.g. "play current measure"
///   always plays the measure exactly as written, regardless of which
///   occurrence(s) of it a `sequence` entry might otherwise select.
/// - `sequence_entry_ranges`, when `Some`, names the exact `sequence`
///   entry/entries to play by their 0-based index into `score.sequence`
///   (see [`expand_for_sequence_entries`]) instead of resolving
///   `start_index`/`end_index` by written-index search — the only way to
///   correctly select a specific occurrence of a repeated label. Ignored
///   when `score.sequence` is `None`.
///
/// Falls back to the original written range if either endpoint has no
/// reachable position, or if `start_index > end_index`.
pub fn expand_for_measure_range(
    score: &Score,
    start_index: usize,
    end_index: usize,
    extend_to_last_occurrence: bool,
    respect_sequence: bool,
    sequence_entry_ranges: Option<&[std::ops::RangeInclusive<usize>]>,
) -> Result<(Score, usize, usize), IrrecoverableError> {
    // Checked ahead of the `start_index > end_index` guard below: an entry
    // range is resolved directly from `score.sequence`, independent of
    // `start_index`/`end_index`, so it must not be skipped just because the
    // selected entries' *written* measure indices happen to run in reverse
    // (e.g. selecting `Y, X` in `X, Y(-b), Y, X`, where `Y`'s written measure
    // comes after `X`'s despite `Y` being selected first).
    if respect_sequence {
        if let Some((expanded, _, start, end)) =
            sequence_entry_ranges.and_then(|entries| expand_for_sequence_entries(score, entries))
        {
            return Ok((expanded, start, end));
        }
    }
    if start_index > end_index {
        return Ok((score.clone(), start_index, end_index));
    }
    if !respect_sequence {
        return Ok((score.clone(), start_index, end_index));
    }
    let (expanded, origins) = expand_navigation_with_origins(score)?;
    let mapped = earliest_playback_position(&origins, start_index, 0).and_then(|start_pos| {
        let mut end_positions = origins
            .iter()
            .enumerate()
            .skip(start_pos)
            .filter(|(_, &origin)| origin == end_index);
        let end_pos = if extend_to_last_occurrence {
            end_positions.next_back()
        } else {
            end_positions.next()
        };
        end_pos.map(|(pos, _)| (start_pos, pos))
    });
    match mapped {
        Some((start_pos, end_pos)) => Ok((expanded, start_pos, end_pos)),
        None => Ok((score.clone(), start_index, end_index)),
    }
}
