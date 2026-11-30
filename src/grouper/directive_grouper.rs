use crate::ast::grouped::{MeasureDirectives, TimeSignature};
use crate::ast::parsed::{Accidental, BarLineKind, KeyChange, Note, NoteName, ScoreEvent};
use crate::error::Spanned;

#[path = "tempo.rs"]
mod tempo;
use tempo::TempoState;

pub(super) struct DirectiveGrouper {
    tempo: TempoState,
    current_time_sig: TimeSignature,
    current_key: KeyChange,
    current_merge_duplicate_measures_across_parts: bool,
    current_hide_resting_parts: bool,
    bpm_changed: bool,
    time_sig_changed: bool,
    key_changed: bool,
}

impl DirectiveGrouper {
    /// `merge_duplicate_measures_across_parts`/`hide_resting_parts` seed the sticky
    /// carry-forward state with the score-wide `metadata` default (or its hardcoded
    /// default when unset in `metadata`); a directive line can override either from
    /// the measure it appears on until the next occurrence.
    pub(super) fn new(
        merge_duplicate_measures_across_parts: bool,
        hide_resting_parts: bool,
    ) -> Self {
        Self {
            tempo: TempoState::default(),
            current_time_sig: TimeSignature {
                numerator: 4,
                denominator: 4,
            },
            current_key: KeyChange {
                note: Note {
                    name: NoteName::C,
                    octave: 4,
                    accidental: Accidental::Natural,
                },
            },
            current_merge_duplicate_measures_across_parts: merge_duplicate_measures_across_parts,
            current_hide_resting_parts: hide_resting_parts,
            bpm_changed: true,
            time_sig_changed: true,
            key_changed: true,
        }
    }

    pub(super) fn process_all(
        mut self,
        directive_events_per_measure: &[Vec<Spanned<ScoreEvent>>],
    ) -> Vec<MeasureDirectives> {
        let mut result = Vec::new();
        for events in directive_events_per_measure {
            let mut annotation = None;
            let mut pending_label: Option<String> = None;
            let mut pending_system_break = false;
            for event in events {
                match &event.value {
                    ScoreEvent::BpmChange(bpm) => {
                        self.bpm_changed |= self.tempo.set_fixed(*bpm);
                    }
                    ScoreEvent::TimeSignatureChange {
                        numerator,
                        denominator,
                    } => {
                        let new_time_sig = TimeSignature {
                            numerator: *numerator,
                            denominator: *denominator,
                        };
                        if new_time_sig != self.current_time_sig {
                            self.time_sig_changed = true;
                        }
                        self.current_time_sig = new_time_sig;
                    }
                    ScoreEvent::KeyChange(kc) => {
                        if *kc != self.current_key {
                            self.key_changed = true;
                        }
                        self.current_key = kc.clone();
                    }
                    ScoreEvent::Annotation(text) => annotation = Some(text.clone()),
                    ScoreEvent::LabelChange(text) => {
                        pending_label = Some(text.clone());
                    }
                    ScoreEvent::MergeDuplicateMeasuresAcrossPartsChange(value) => {
                        self.current_merge_duplicate_measures_across_parts = *value;
                    }
                    ScoreEvent::HideRestingPartsChange(value) => {
                        self.current_hide_resting_parts = *value;
                    }
                    ScoreEvent::SystemBreak => {
                        pending_system_break = true;
                    }
                    _ => {}
                }
            }
            let tempo_diagnostics = self.tempo.apply_measure(events, &mut annotation);
            result.push(MeasureDirectives {
                tempo_extender: self.tempo.take_extender(&self.current_time_sig),
                playback_tempo: self.tempo.take_measure(&self.current_time_sig),
                tempo_diagnostics,
                bpm: if self.bpm_changed {
                    Some(self.tempo.fixed_bpm())
                } else {
                    None
                },
                time_signature: if self.time_sig_changed {
                    Some(TimeSignature {
                        numerator: self.current_time_sig.numerator,
                        denominator: self.current_time_sig.denominator,
                    })
                } else {
                    None
                },
                key: if self.key_changed {
                    Some(self.current_key.clone())
                } else {
                    None
                },
                annotation,
                label: pending_label,
                merge_duplicate_measures_across_parts: self
                    .current_merge_duplicate_measures_across_parts,
                hide_resting_parts: self.current_hide_resting_parts,
                system_break: pending_system_break,
                closing_bar_line: closing_bar_line(events),
            });
            self.bpm_changed = false;
            self.time_sig_changed = false;
            self.key_changed = false;
        }
        result
    }
}

/// The `barline=` kind on a measure's directive line (the last one wins).
fn closing_bar_line(events: &[Spanned<ScoreEvent>]) -> BarLineKind {
    events
        .iter()
        .rev()
        .find_map(|event| match event.value {
            ScoreEvent::BarLine(kind) => Some(kind),
            _ => None,
        })
        .unwrap_or_default()
}
