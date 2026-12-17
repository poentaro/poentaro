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

/// Narrows the clip `start..=end` of `origins` to begin at written measure
/// `start_index` of its first `sequence` entry and stop at `end_index` of its
/// last, so part of an occurrence can play on its own. An end its entry
/// doesn't play leaves that entry whole.
fn clip_within_entries(
    origins: &[super::ExpandedMeasureOrigin],
    clip: std::ops::RangeInclusive<usize>,
    start_index: usize,
    end_index: usize,
) -> std::ops::RangeInclusive<usize> {
    let position_in_entry_of = |position: usize, written_index: usize| {
        let entry = origins.get(position)?.sequence_entry_index;
        origins.iter().position(|origin| {
            origin.sequence_entry_index == entry && origin.written_measure_index == written_index
        })
    };
    let start = position_in_entry_of(*clip.start(), start_index).unwrap_or(*clip.start());
    let end = position_in_entry_of(*clip.end(), end_index).unwrap_or(*clip.end());
    if start <= end {
        start..=end
    } else {
        clip
    }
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
///   (see [`expand_for_sequence_entries`]), and `start_index`/`end_index`
///   are then read within the first and last of them — the only way to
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
    // range is resolved in performance order, so it must not be skipped just because the
    // selected entries' *written* measure indices happen to run in reverse
    // (e.g. selecting `Y, X` in `X, Y(-b), Y, X`, where `Y`'s written measure
    // comes after `X`'s despite `Y` being selected first).
    if respect_sequence {
        if let Some((expanded, origins, start, end)) =
            sequence_entry_ranges.and_then(|entries| expand_for_sequence_entries(score, entries))
        {
            let clip = clip_within_entries(&origins, start..=end, start_index, end_index);
            return Ok((expanded, *clip.start(), *clip.end()));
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
