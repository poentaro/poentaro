use std::collections::HashMap;

use crate::ast::grouped::Score;
use crate::ast::parsed::PartKind;
use crate::error::IrrecoverableError;
use crate::parser::parts_parser::DEFAULT_PART_VOLUME;

pub use crate::ast::parsed::NumberedPitch;

mod channel_volume;
mod chord_voicing;
mod event_processing;
mod fermata;
pub(crate) mod metronome;
mod midi_notes;
mod navigation;
#[cfg(feature = "wav")]
mod practice_timeline;
mod score_events;
mod timing;
mod timing_note_events;
mod timing_note_timings;
mod timing_range;
use channel_volume::channel_volume_control_value;
use event_processing::{flush_pending_ties, flush_pending_ties_at_tick};
pub(crate) use midi_notes::{duration_to_ticks, resolve_midi_note_with_accidental};
pub use navigation::{
    earliest_playback_position, expand_for_measure_range, expand_navigation,
    expand_navigation_with_note_positions, expand_navigation_with_origins, ExpandedMeasureOrigin,
};
use score_events::write_score_events;
const DEFAULT_MICROS_PER_BEAT: u32 = 500_000;
pub(crate) const TPQ: u16 = 480; // ticks per quarter note
use crate::grouper::DEFAULT_VELOCITY;
const CHORD_CHANNEL: u8 = 3;
const PERCUSSION_CHANNEL: u8 = 9;
const GM_STANDARD_KIT_PROGRAM: u8 = 0;

fn part_index_to_midi_channel(index: usize) -> u8 {
    // Skip CHORD_CHANNEL (3) and GM drum channel (9).
    let raw = index as u8;
    let after_chord = if raw >= CHORD_CHANNEL { raw + 1 } else { raw };
    if after_chord >= 9 {
        after_chord + 1
    } else {
        after_chord
    }
}

/// A melodic part's MIDI channel and instrument, keyed by the part's own
/// (stable, unique) name rather than its positional index within any single
/// measure's `parts` vec — a `sequence` `(-abbrev ...)` omission removes
/// that part from some measures' `parts` vecs (see `navigation::build_expanded`),
/// which shifts positional indices of the parts that remain, but never
/// changes their relative order or a part's own name.
pub(crate) struct PartChannelAssignment {
    name: Option<String>,
    channel: u8,
    soundfont: u8,
    volume: u8,
}

/// Assigns each distinct melodic part appearing anywhere in `measures` a
/// stable channel, in order of first appearance across all measures (not
/// just the first one) — so a part that's absent from the first measure
/// (e.g. because that occurrence omitted it) still gets a channel and
/// instrument from wherever it's first seen.
fn build_part_channel_assignments(
    measures: &[crate::ast::grouped::MultiPartMeasure],
) -> Vec<PartChannelAssignment> {
    let mut assignments: Vec<PartChannelAssignment> = Vec::new();
    for measure in measures {
        for slice in measure
            .parts
            .iter()
            .map(|r| r.slice())
            .filter(|p| is_melodic(p.kind) && !p.is_alternative_line())
        {
            if assignments.iter().any(|a| a.name == slice.name) {
                continue;
            }
            let channel = part_index_to_midi_channel(assignments.len());
            assignments.push(PartChannelAssignment {
                name: slice.name.clone(),
                channel,
                soundfont: slice.soundfont.0,
                volume: slice.volume,
            });
        }
    }
    assignments
}

// `assignments` is always built from the same measures being rendered here
// (see call sites), so every part looked up is present; channel 0 is an
// arbitrary but harmless fallback that's never actually reached.
fn channel_for_part(assignments: &[PartChannelAssignment], name: &Option<String>) -> u8 {
    assignments
        .iter()
        .find(|a| &a.name == name)
        .map_or(0, |a| a.channel)
}

fn is_melodic(kind: PartKind) -> bool {
    matches!(kind, PartKind::Notes)
}

fn parts_matching(
    measure: &crate::ast::grouped::MultiPartMeasure,
    matches: impl Fn(PartKind) -> bool,
) -> Vec<&crate::ast::grouped::PartSlice> {
    measure
        .parts
        .iter()
        .map(|r| r.slice())
        .filter(|p| matches(p.kind) && !p.is_alternative_line())
        .collect()
}

pub(crate) struct RawEvent {
    pub(crate) tick: u32,
    pub(crate) kind: RawKind,
}

pub(crate) enum RawKind {
    Tempo(u32),
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        note: u8,
    },
    ProgramChange {
        channel: u8,
        program: u8,
    },
    ControlChange {
        channel: u8,
        controller: u8,
        value: u8,
    },
}

/// Pending-tie tracking for all three channel groups (melodic, chord, percussion), plus
/// each chord part's previous voicing (see [`ChordPartState`]), bundled so
/// `process_measure` can thread them through as a single argument.
#[derive(Default)]
pub(crate) struct TieState {
    /// Keyed by MIDI channel (a part's channel is a stable identity for the
    /// lifetime of a render, see [`PartChannelAssignment`]) rather than by
    /// position in any single measure's part list.
    per_part_ties: HashMap<u8, HashMap<u8, u32>>,
    chord_parts: Vec<ChordPartState>,
    percussion_ties: HashMap<u8, u32>,
}

/// One chord part's cross-measure playback state.
#[derive(Default)]
pub(crate) struct ChordPartState {
    pub(crate) ties: HashMap<u8, u32>,
    /// The last voicing this part sounded, which the next chord leads from (see
    /// [`chord_voicing`]).
    pub(crate) previous_voicing: Option<chord_voicing::ChordVoicing>,
}

impl TieState {
    fn flush(mut self, raw: &mut Vec<RawEvent>, current_tick: u32) {
        flush_pending_ties(raw, self.per_part_ties.into_iter().collect());
        for chord_part in &mut self.chord_parts {
            flush_pending_ties_at_tick(&mut chord_part.ties, current_tick, raw, CHORD_CHANNEL);
        }
        flush_pending_ties_at_tick(
            &mut self.percussion_ties,
            current_tick,
            raw,
            PERCUSSION_CHANNEL,
        );
    }
}

fn write_program_change_preamble(
    score: &Score,
    part_channels: &[PartChannelAssignment],
    metronome: bool,
    raw: &mut Vec<RawEvent>,
) {
    for assignment in part_channels {
        raw.push(RawEvent {
            tick: 0,
            kind: RawKind::ProgramChange {
                channel: assignment.channel,
                program: assignment.soundfont,
            },
        });
        raw.push(RawEvent {
            tick: 0,
            kind: RawKind::ControlChange {
                channel: assignment.channel,
                controller: 7,
                value: channel_volume_control_value(assignment.volume),
            },
        });
    }

    let chord_part = score.measures.iter().find_map(|measure| {
        measure
            .parts
            .iter()
            .find(|r| r.slice().kind == PartKind::Chords)
    });
    let chord_program = chord_part.map(|r| r.slice().soundfont.0).unwrap_or(0);
    let chord_volume = chord_part
        .map(|r| r.slice().volume)
        .unwrap_or(DEFAULT_PART_VOLUME);
    raw.push(RawEvent {
        tick: 0,
        kind: RawKind::ProgramChange {
            channel: CHORD_CHANNEL,
            program: chord_program,
        },
    });
    raw.push(RawEvent {
        tick: 0,
        kind: RawKind::ControlChange {
            channel: CHORD_CHANNEL,
            controller: 7,
            value: channel_volume_control_value(chord_volume),
        },
    });

    let has_percussion = score.measures.iter().any(|measure| {
        measure
            .parts
            .iter()
            .any(|r| r.slice().kind == PartKind::Percussion)
    });
    if has_percussion || metronome {
        // Percussion parts and the metronome share channel 9; per-part channel volume (CC7)
        // isn't meaningful on a shared channel without a per-note-velocity refactor, so it's
        // skipped here. Exactly one Standard Kit program change covers all of them.
        raw.push(RawEvent {
            tick: 0,
            kind: RawKind::ProgramChange {
                channel: PERCUSSION_CHANNEL,
                program: GM_STANDARD_KIT_PROGRAM,
            },
        });
    }
}

pub fn write_midi(score: &Score) -> Result<Vec<u8>, IrrecoverableError> {
    write_midi_with_metronome(score, false)
}

/// Like [`write_midi`], but when `metronome` is `true` also writes a click on every beat
/// (accented on the first beat of each measure) to the percussion channel.
pub fn write_midi_with_metronome(
    score: &Score,
    metronome: bool,
) -> Result<Vec<u8>, IrrecoverableError> {
    write_playback_midi(score, metronome, false).map(|(midi, _)| midi)
}

pub(crate) fn write_playback_midi(
    score: &Score,
    metronome: bool,
    count_in: bool,
) -> Result<(Vec<u8>, f64), IrrecoverableError> {
    let opening = score.measures.first().filter(|_| count_in);
    let mut raw: Vec<RawEvent> = Vec::new();
    let part_channels = build_part_channel_assignments(&score.measures);
    write_program_change_preamble(
        score,
        &part_channels,
        metronome || opening.is_some(),
        &mut raw,
    );

    let (start_tick, count_in_seconds) = opening.map_or((0, 0.0), |first| {
        metronome::prepend_count_in(first, &mut raw)
    });
    let score_event_start = raw.len();
    let measure_start_ticks =
        write_score_events(&score.measures, start_tick, &mut raw, &part_channels)?;
    let current_tick = measure_start_ticks.last().copied().unwrap_or(start_tick);

    if metronome {
        raw.extend(metronome::metronome_events(
            &score.measures,
            &measure_start_ticks,
        ));
    }

    let holds = fermata::FermataHolds::new(&score.measures, &measure_start_ticks);
    for event in raw.iter_mut().skip(score_event_start) {
        event.tick = holds.playback_tick(event.tick);
    }
    // A final held rest can outlast the last sounding MIDI event.
    let end_tick = if holds.is_empty() {
        0
    } else {
        holds.playback_tick(current_tick)
    };
    sort_raw_events(&mut raw);

    let track = build_track_events(&raw, end_tick);
    Ok((write_smf(track)?, count_in_seconds))
}

#[cfg(feature = "wav")]
pub(crate) use practice_timeline::{practice_timeline, CountIn};
pub(crate) use timing::PlaybackTimeline;

pub use timing_note_timings::note_timings_for_pitch_input;
pub(crate) use timing_note_timings::rhythm_preview_cursors;

pub use timing::{
    build_measure_range_score, measure_start_times_seconds, note_timings_seconds,
    note_timings_seconds_for_literal_range, note_timings_seconds_for_range, NoteTiming,
};
#[cfg(test)]
pub(crate) use timing_range::write_midi_for_measure_range_with_metronome;

mod smf_writer;
mod tempo_events;
use smf_writer::{build_track_events, sort_raw_events, write_smf};

#[cfg(test)]
mod channel_volume_tests;
#[cfg(test)]
mod percussion_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_dynamics;
#[cfg(test)]
mod tests_metronome;
#[cfg(test)]
mod tests_part_channel_assignment;

#[cfg(test)]
mod tests_tempo;

#[cfg(test)]
mod tests_fermata;

#[cfg(test)]
mod tests_note_timing_measures;
