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
