use crate::ast::grouped::{PlaybackTempo, TempoExtender, TimeSignature};
use crate::ast::parsed::{ScoreEvent, TempoChange, TempoDirection};
use crate::error::{Diagnostic, RecoverableError, Spanned};

pub(super) const DEFAULT_BPM: u32 = 120;

pub(super) struct TempoState {
    fixed_bpm: u32,
    playback: Option<PlaybackTempo>,
    restore_bpm: Option<f64>,
    extender: Option<PendingExtender>,
}

/// The rest of a `tempo=...` change's extender line, still to be drawn.
struct PendingExtender {
    remaining_quarter_notes: f64,
    starts_with_marking: bool,
}

impl Default for TempoState {
    fn default() -> Self {
        Self {
            fixed_bpm: DEFAULT_BPM,
            playback: None,
            restore_bpm: None,
            extender: None,
        }
    }
}

impl TempoState {
    /// Returns whether the fixed BPM should appear on the score.
    pub(super) fn set_fixed(&mut self, bpm: u32) -> bool {
        self.extender = None;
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
        let mut changes = events.iter().filter_map(|event| match &event.value {
            ScoreEvent::TempoChange(change) => Some(Spanned::new(change, event.span)),
            _ => None,
        });
        let mut diagnostics = Vec::new();
        if let Some(change) = changes.next() {
            match self.apply(change.value) {
                Ok(marking) => {
                    *annotation = Some(match annotation.take() {
                        Some(text) => format!("{marking}   {text}"),
                        None => marking,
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

    /// Applies one change and returns the marking it prints.
    fn apply(&mut self, change: &TempoChange) -> Result<String, &'static str> {
        match change {
            TempoChange::Ramp {
                direction,
                target_bpm,
                quarter_notes,
                marking,
                extender,
            } => {
                let start_bpm = self
                    .playback
                    .map_or(f64::from(self.fixed_bpm), |tempo| tempo.bpm_at(0.0));
                let target_bpm = f64::from(*target_bpm);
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
                    remaining_quarter_notes: f64::from(*quarter_notes),
                });
                self.extender = extender.then(|| PendingExtender {
                    remaining_quarter_notes: f64::from(*quarter_notes),
                    starts_with_marking: true,
                });
                Ok(marking
                    .clone()
                    .unwrap_or_else(|| direction.marking().to_owned()))
            }
            TempoChange::Restore => {
                let bpm = self
                    .restore_bpm
                    .take()
                    .ok_or("a tempo needs a preceding tempo transition")?;
                self.extender = None;
                self.playback = Some(PlaybackTempo {
                    start_bpm: bpm,
                    target_bpm: bpm,
                    remaining_quarter_notes: 0.0,
                });
                Ok("a tempo".to_owned())
            }
        }
    }

    pub(super) fn take_measure(&mut self, meter: &TimeSignature) -> Option<PlaybackTempo> {
        let tempo = self.playback?;
        let quarter_notes = measure_quarter_notes(meter);
        self.playback = Some(PlaybackTempo {
            start_bpm: tempo.bpm_at(quarter_notes),
            target_bpm: tempo.target_bpm,
            remaining_quarter_notes: (tempo.remaining_quarter_notes - quarter_notes).max(0.0),
        });
        Some(tempo)
    }

    /// The part of the active extender line that falls in this measure.
    pub(super) fn take_extender(&mut self, meter: &TimeSignature) -> Option<TempoExtender> {
        let pending = self.extender.take()?;
        let quarter_notes = measure_quarter_notes(meter);
        let left = pending.remaining_quarter_notes - quarter_notes;
        self.extender = (left > 0.0).then_some(PendingExtender {
            remaining_quarter_notes: left,
            starts_with_marking: false,
        });
        Some(TempoExtender {
            starts_with_marking: pending.starts_with_marking,
            end_fraction: (left < 0.0).then(|| pending.remaining_quarter_notes / quarter_notes),
        })
    }
}

fn measure_quarter_notes(meter: &TimeSignature) -> f64 {
    f64::from(meter.numerator) * 4.0 / f64::from(meter.denominator)
}
