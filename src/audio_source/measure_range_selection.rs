#[cfg(feature = "wav")]
use itertools::Itertools;

#[cfg(feature = "wav")]
use crate::ast::parsed::AlternativeLine;

/// A measure range to synthesize, plus how its end measure should be
/// resolved when it recurs later in the performance (due to a repeat/jump).
///
/// When `extend_to_last_occurrence` is `true`, the end measure is extended
/// through its last occurrence — this is what the web app's "play from
/// current measure" (which always passes the score's literal last written
/// measure as the range end) needs to follow the repeat to the true end.
/// When `false`, the range stops at the end measure's first occurrence at or
/// after the start — what an exact range selection (e.g. "play current
/// measure") needs to avoid overrunning into a later repeat/jump pass.
///
/// When `respect_sequence` is `false`, D.C./D.S. markers and `sequence`
/// (and any part omissions it applies) are ignored: the range plays exactly
/// as written. This is what "play current measure" needs — it always plays
/// what is written, regardless of how `sequence` might otherwise reorder
/// or omit parts for that measure's occurrence(s). "Play from current
/// measure" passes `true` so it follows `sequence` to the true end.
///
/// `sequence_entry_ranges`, when `Some`, names the exact `sequence`
/// entry/entries `range` refers to by their 0-based index into
/// `score.sequence` (the order entries are written in `sequence`) rather
/// than leaving `range`'s written measure indices to be resolved by
/// earliest/last-occurrence search. This is what the sequence-jump
/// toolbar's "play selected sequence range" needs: without it, a repeated
/// label (e.g. `A, B(-x), B`) can't be disambiguated, since every
/// occurrence of `B` shares the same written measure range and search
/// always finds the first one.
pub struct MeasureRangeSelection {
    pub range: std::ops::RangeInclusive<usize>,
    pub extend_to_last_occurrence: bool,
    pub respect_sequence: bool,
    pub sequence_entry_ranges: Option<Vec<std::ops::RangeInclusive<usize>>>,
}

#[cfg(feature = "wav")]
impl MeasureRangeSelection {
    /// `enabled_tracks` as parts that sound. A `sequence` entry plays an
    /// alternative line (`S.2`) in its part's place, so enabling only that
    /// line enables the part.
    pub(super) fn sounding_tracks(&self, enabled_tracks: Option<&[String]>) -> Option<Vec<String>> {
        let tracks = enabled_tracks?.iter().cloned();
        if self.sequence_entry_ranges.is_none() {
            return Some(tracks.collect());
        }
        Some(
            tracks
                .map(|name| AlternativeLine::of(&name).map_or(name, |line| line.base))
                .unique()
                .collect(),
        )
    }
}
