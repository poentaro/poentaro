/// The tempo before any `bpm=`.
pub(crate) const DEFAULT_BPM: u32 = 120;

/// The written tempo at a barline, and the remaining portion of a ramp.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PlaybackTempo {
    pub(crate) start_bpm: f64,
    pub(crate) target_bpm: f64,
    pub(crate) remaining_quarter_notes: f64,
}

impl PlaybackTempo {
    pub(crate) fn bpm_at(self, quarter_notes: f64) -> f64 {
        if quarter_notes >= self.remaining_quarter_notes {
            return self.target_bpm;
        }
        let progress = quarter_notes / self.remaining_quarter_notes;
        self.start_bpm + (self.target_bpm - self.start_bpm) * progress
    }
}

/// The part of a gradual tempo change's dotted extender line (`tempo=rit:80/8...`)
/// that falls in one measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TempoExtender {
    /// The line starts in this measure, right after the change's marking.
    pub starts_with_marking: bool,
    /// Where the line stops, as a fraction of the measure's length strictly
    /// between 0 and 1; `None` runs it to the measure's bar line.
    pub end_fraction: Option<f64>,
}
