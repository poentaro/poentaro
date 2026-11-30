use crate::ast::grouped::MultiPartMeasure;

use super::{RawEvent, RawKind, TPQ};

/// MIDI tempo is a 24-bit count of microseconds per quarter note.
fn micros_per_beat(bpm: f64) -> u32 {
    (60_000_000.0 / bpm).clamp(1.0, f64::from(0xFF_FFFFu32)) as u32
}

pub(super) fn append(
    measure: &MultiPartMeasure,
    start_tick: u32,
    duration_ticks: u32,
    raw: &mut Vec<RawEvent>,
) {
    let mut push = |offset, bpm| {
        raw.push(RawEvent {
            tick: start_tick + offset,
            kind: RawKind::Tempo(micros_per_beat(bpm)),
        });
    };
    let Some(tempo) = measure.playback_tempo else {
        if let Some(bpm) = measure.bpm {
            push(0, f64::from(bpm));
        }
        return;
    };

    let tpq = f64::from(TPQ);
    let end = (tempo.remaining_quarter_notes * tpq).round() as u32;
    // Sample the ramp 16 times per quarter note and hit its exact endpoint.
    // Leave the next barline's tempo to the next measure.
    let step = TPQ / 16;
    push(0, tempo.bpm_at(0.0));
    for tick in (u32::from(step)..end.min(duration_ticks)).step_by(usize::from(step)) {
        push(tick, tempo.bpm_at(f64::from(tick) / tpq));
    }
    if end > 0 && end < duration_ticks {
        push(end, tempo.target_bpm);
    }
}
