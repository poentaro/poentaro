use crate::ast::grouped::MultiPartMeasure;
use crate::ast::parsed::{KeyChange, PartKind};
use crate::error::IrrecoverableError;

use super::event_processing::{
    process_chord_events, process_measure_notes, process_percussion_events,
};
use super::{
    channel_for_part, is_melodic, parts_matching, tempo_events, ChordPartState,
    PartChannelAssignment, RawEvent, TieState,
};

pub(super) fn write_score_events(
    measures: &[MultiPartMeasure],
    mut tick: u32,
    raw: &mut Vec<RawEvent>,
    part_channels: &[PartChannelAssignment],
) -> Result<Vec<u32>, IrrecoverableError> {
    let mut ties = TieState::default();
    let mut active_key = KeyChange::default();
    let mut boundaries = vec![tick];
    for measure in measures {
        tick = process_measure(
            measure,
            tick,
            raw,
            &mut ties,
            &mut active_key,
            part_channels,
        )?;
        boundaries.push(tick);
    }
    ties.flush(raw, tick);
    Ok(boundaries)
}

fn process_measure(
    measure: &MultiPartMeasure,
    current_tick: u32,
    raw: &mut Vec<RawEvent>,
    tie_state: &mut TieState,
    active_key: &mut KeyChange,
    part_channels: &[PartChannelAssignment],
) -> Result<u32, IrrecoverableError> {
    let TieState {
        per_part_ties,
        chord_parts: chord_part_states,
        percussion_ties,
    } = tie_state;
    if let Some(key) = &measure.key {
        *active_key = key.clone();
    }

    let mut measure_duration: u32 = 0;

    // Ditto parts still sound — only rendering skips them.
    let notes_parts = parts_matching(measure, is_melodic);

    for part in &notes_parts {
        let channel = channel_for_part(part_channels, &part.name);
        let ties = per_part_ties.entry(channel).or_default();
        let part_duration =
            process_measure_notes(part, current_tick, raw, ties, active_key, channel)?;
        if part_duration > measure_duration {
            measure_duration = part_duration;
        }
    }

    let chord_parts = parts_matching(measure, |kind| kind == PartKind::Chords);

    while chord_part_states.len() < chord_parts.len() {
        chord_part_states.push(ChordPartState::default());
    }

    for (part, state) in chord_parts.iter().zip(chord_part_states.iter_mut()) {
        let chord_duration = process_chord_events(part, current_tick, raw, active_key, state);
        if chord_duration > measure_duration {
            measure_duration = chord_duration;
        }
    }

    let percussion_parts = parts_matching(measure, |kind| kind == PartKind::Percussion);

    for part in &percussion_parts {
        // All percussion parts share channel 9, so their tied notes are tracked in one
        // shared map keyed by GM key number, which is unique per percussion part by
        // construction.
        let percussion_duration =
            process_percussion_events(part, current_tick, raw, percussion_ties);
        if percussion_duration > measure_duration {
            measure_duration = percussion_duration;
        }
    }

    tempo_events::append(measure, current_tick, measure_duration, raw);
    Ok(current_tick + measure_duration)
}
