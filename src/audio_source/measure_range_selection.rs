#[cfg(feature = "midi")]
use itertools::Itertools;

#[cfg(feature = "midi")]
use crate::ast::parsed::AlternativeLine;
pub use crate::excerpt::MeasureRangeSelection;

#[cfg(feature = "midi")]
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
