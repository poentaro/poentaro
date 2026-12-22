//! A passage cut out of a score to stand on its own, for exporting only the
//! selected measures (see [`MeasureRangeSelection::excerpt`]).

use crate::ast::grouped::Score;
use crate::error::IrrecoverableError;
use crate::filters::ResolvedPartVisibility;

/// Which parts and which measures an export draws.
#[derive(Clone, Copy)]
pub struct ExportScope<'a> {
    pub visibility: &'a ResolvedPartVisibility,
    /// `None` draws every measure.
    pub excerpt: Option<&'a MeasureRangeSelection>,
}

impl<'a> ExportScope<'a> {
    /// Every measure of the parts `visibility` shows.
    pub fn whole(visibility: &'a ResolvedPartVisibility) -> Self {
        ExportScope {
            visibility,
            excerpt: None,
        }
    }
}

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

impl MeasureRangeSelection {
    /// The measures this selection plays, as a score of their own: the same
    /// occurrence Play Selection plays (a `sequence` entry with its
    /// `WITH`/`WITHOUT`/`ONLY`), opening with the key, time signature and
    /// tempo in force there, and numbered from the selection's first written
    /// measure. `None` when the score has no measures.
    pub fn excerpt(&self, score: &Score) -> Result<Option<Score>, IrrecoverableError> {
        #[cfg(feature = "midi")]
        {
            let (expanded, start, end) = crate::midi::expand_for_measure_range(
                score,
                *self.range.start(),
                *self.range.end(),
                self.extend_to_last_occurrence,
                self.respect_sequence,
                self.sequence_entry_ranges.as_deref(),
            )?;
            let first_written = (*self.range.start()).min(*self.range.end());
            Ok(
                crate::midi::build_measure_range_score(&expanded, start, end).map(|excerpt| {
                    Score {
                        first_measure_number: score.first_measure_number
                            + first_written.min(score.measures.len().saturating_sub(1)),
                        ..excerpt
                    }
                }),
            )
        }
        #[cfg(not(feature = "midi"))]
        {
            let _ = score;
            Err(IrrecoverableError::new(
                crate::error::IrrecoverableErrorKind::internal_invariant(
                    crate::error::Span::new(0, 0),
                    "internal invariant: excerpts follow playback order, which needs the midi feature",
                ),
            ))
        }
    }
}

/// `score` cut to `excerpt`; the whole of it when `excerpt` is `None` or the
/// score has no measures.
pub fn cut(
    score: Score,
    excerpt: Option<&MeasureRangeSelection>,
) -> Result<Score, IrrecoverableError> {
    match excerpt {
        None => Ok(score),
        Some(excerpt) => Ok(excerpt.excerpt(&score)?.unwrap_or(score)),
    }
}

#[cfg(test)]
#[path = "excerpt_tests.rs"]
mod tests;
