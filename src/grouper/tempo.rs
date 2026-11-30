use crate::ast::grouped::{PlaybackTempo, TimeSignature};
use crate::ast::parsed::{ScoreEvent, TempoChange, TempoDirection};
use crate::error::{Diagnostic, RecoverableError, Spanned};

pub(super) const DEFAULT_BPM: u32 = 120;

pub(super) struct TempoState {
    fixed_bpm: u32,
    playback: Option<PlaybackTempo>,
    restore_bpm: Option<f64>,
}

impl Default for TempoState {
    fn default() -> Self {
        Self {
            fixed_bpm: DEFAULT_BPM,
            playback: None,
            restore_bpm: None,
        }
    }
}

impl TempoState {
    /// Returns whether the fixed BPM should appear on the score.
    pub(super) fn set_fixed(&mut self, bpm: u32) -> bool {
        let changed = self.playback.take().is_some() || self.fixed_bpm != bpm;
        self.fixed_bpm = bpm;
        changed
    }

    pub(super) fn fixed_bpm(&self) -> u32 {
        self.fixed_bpm
    }

    pub(super) fn apply_measure(
        &mut self,
        events: &[Spanned<ScoreEvent>],
        annotation: &mut Option<String>,
    ) -> Vec<Diagnostic> {
        let mut changes = events.iter().filter_map(|event| match event.value {
            ScoreEvent::TempoChange(change) => Some(Spanned::new(change, event.span)),
            _ => None,
        });
        let mut diagnostics = Vec::new();
        if let Some(change) = changes.next() {
            match self.apply(change.value) {
                Ok(marking) => {
                    *annotation = Some(match annotation.take() {
                        Some(text) => format!("{marking}   {text}"),
                        None => marking.to_string(),
                    });
                }
                Err(message) => diagnostics.push(Diagnostic::Error(RecoverableError::general(
                    change.span,
                    message,
                ))),
            }
        }
        diagnostics.extend(changes.map(|change| {
            Diagnostic::Error(RecoverableError::general(
                change.span,
                "write only one tempo instruction per measure",
            ))
        }));
        diagnostics
    }

    fn apply(&mut self, change: TempoChange) -> Result<&'static str, &'static str> {
        match change {
            TempoChange::Ramp {
                direction,
                target_bpm,
                quarter_notes,
            } => {
                let start_bpm = self
                    .playback
                    .map_or(f64::from(self.fixed_bpm), |tempo| tempo.bpm_at(0.0));
                let target_bpm = f64::from(target_bpm);
                if let TempoDirection::Slower = direction {
                    if target_bpm >= start_bpm {
                        return Err("rit. needs a target below the current BPM");
                    }
                } else if target_bpm <= start_bpm {
                    return Err("accel. needs a target above the current BPM");
                }
                self.restore_bpm = Some(start_bpm);
                self.playback = Some(PlaybackTempo {
                    start_bpm,
                    target_bpm,
                    remaining_quarter_notes: f64::from(quarter_notes),
                });
                Ok(direction.marking())
            }
            TempoChange::Restore => {
                let bpm = self
                    .restore_bpm
                    .take()
                    .ok_or("a tempo needs a preceding tempo transition")?;
                self.playback = Some(PlaybackTempo {
                    start_bpm: bpm,
                    target_bpm: bpm,
                    remaining_quarter_notes: 0.0,
                });
                Ok("a tempo")
            }
        }
    }

    pub(super) fn take_measure(&mut self, meter: &TimeSignature) -> Option<PlaybackTempo> {
        let tempo = self.playback?;
        let quarter_notes = f64::from(meter.numerator) * 4.0 / f64::from(meter.denominator);
        self.playback = Some(PlaybackTempo {
            start_bpm: tempo.bpm_at(quarter_notes),
            target_bpm: tempo.target_bpm,
            remaining_quarter_notes: (tempo.remaining_quarter_notes - quarter_notes).max(0.0),
        });
        Some(tempo)
    }
}
