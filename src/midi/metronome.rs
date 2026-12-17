use crate::ast::grouped::{MultiPartMeasure, TimeSignature};

use super::{tempo_events, RawEvent, RawKind, DEFAULT_MICROS_PER_BEAT, PERCUSSION_CHANNEL, TPQ};

/// General MIDI percussion key for "Metronome Bell", used on the first beat of a measure.
pub(crate) const ACCENT_KEY: u8 = 34;
/// General MIDI percussion key for "Metronome Click", used on every other beat.
pub(crate) const BEAT_KEY: u8 = 33;

const TICK_LENGTH: u32 = TPQ as u32 / 8;
const DEFAULT_TIME_SIGNATURE_NUMERATOR: u8 = 4;
const DEFAULT_TIME_SIGNATURE_DENOMINATOR: u8 = 4;

/// One click per beat across every measure, accented on the first beat of each measure.
///
/// `measure_start_ticks` holds each measure's start tick plus the end tick of the last
/// measure, so its length is `measures.len() + 1`. The time signature carries forward
/// from the last measure that set one, falling back to 4/4.
pub(super) fn metronome_events(
    measures: &[MultiPartMeasure],
    measure_start_ticks: &[u32],
) -> Vec<RawEvent> {
    let mut active_time_signature: Option<&TimeSignature> = None;
    measures
        .iter()
        .zip(
            measure_start_ticks
                .iter()
                .zip(measure_start_ticks.iter().skip(1)),
        )
        .flat_map(|(measure, (&start_tick, &end_tick))| {
            if let Some(time_signature) = &measure.time_signature {
                active_time_signature = Some(time_signature);
            }
            clicks(start_tick, end_tick, active_time_signature)
        })
        .collect()
}

/// Add a full bar at the opening tempo, even when the score starts with a pickup.
pub(super) fn prepend_count_in(first: &MultiPartMeasure, raw: &mut Vec<RawEvent>) -> (u32, f64) {
    let time_signature = first.time_signature.as_ref();
    let (numerator, denominator) = meter(time_signature);
    let ticks = u32::from(TPQ) * 4 * u32::from(numerator) / u32::from(denominator.max(1));

    // A zero-duration span emits only the tempo at the start, including for a ramp.
    tempo_events::append(first, 0, 0, raw);
    let micros_per_beat = raw
        .last()
        .and_then(|event| match event.kind {
            RawKind::Tempo(micros) => Some(micros),
            _ => None,
        })
        .unwrap_or(DEFAULT_MICROS_PER_BEAT);
    raw.extend(clicks(0, ticks, time_signature));

    let seconds = f64::from(ticks) / f64::from(TPQ) * f64::from(micros_per_beat) / 1_000_000.0;
    (ticks, seconds)
}

fn clicks(
    start_tick: u32,
    end_tick: u32,
    time_signature: Option<&TimeSignature>,
) -> impl Iterator<Item = RawEvent> {
    let beat_ticks = beat_ticks(time_signature);
    (start_tick..end_tick)
        .step_by(beat_ticks)
        .enumerate()
        .flat_map(|(beat_index, tick)| {
            let note = if beat_index == 0 {
                ACCENT_KEY
            } else {
                BEAT_KEY
            };
            [
                RawEvent {
                    tick,
                    kind: RawKind::NoteOn {
                        velocity: super::DEFAULT_VELOCITY,
                        channel: PERCUSSION_CHANNEL,
                        note,
                    },
                },
                RawEvent {
                    tick: tick + TICK_LENGTH,
                    kind: RawKind::NoteOff {
                        channel: PERCUSSION_CHANNEL,
                        note,
                    },
                },
            ]
        })
}

/// Length of one beat in ticks. Compound meters (6/8, 9/8, 12/8) beat on the dotted quarter.
pub(crate) fn beat_ticks(time_signature: Option<&TimeSignature>) -> usize {
    let (numerator, denominator) = meter(time_signature);
    let denominator_unit_ticks = u32::from(TPQ) * 4 / u32::from(denominator.max(1));
    let is_compound = denominator == 8 && numerator > 3 && numerator % 3 == 0;
    let ticks = if is_compound {
        denominator_unit_ticks * 3
    } else {
        denominator_unit_ticks
    };
    ticks.max(1) as usize
}

fn meter(time_signature: Option<&TimeSignature>) -> (u8, u8) {
    time_signature.map_or(
        (
            DEFAULT_TIME_SIGNATURE_NUMERATOR,
            DEFAULT_TIME_SIGNATURE_DENOMINATOR,
        ),
        |t| (t.numerator, t.denominator),
    )
}
