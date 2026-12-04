use super::pitch_keyboard::ReentryPitch;
use super::range_edit::{overlaps_any, ByteRange, RangeEditResult, SourceEdit};
use crate::ast::parsed::{Accidental, ParsedMeasureSlot, ParsedTrack, PartKind, ScoreEvent};
use crate::parser::score::timed_parser::{NoteHead, TimedUnitHead};
use itertools::Itertools;

/// Replaces the pitch heads of selected explicit notes and rests in a
/// written melodic part. Duration, grouping, and articulation suffixes
/// retain their original spelling. Repeat atoms inherit their anchor pitch.
pub fn reenter_pitch(
    source: &str,
    abbreviation: &str,
    ranges: &[ByteRange],
    pitch: &ReentryPitch,
    tie_fragments: bool,
) -> RangeEditResult {
    let accidental = match pitch.accidental {
        Accidental::Sharp => "#",
        Accidental::Flat => "b",
        Accidental::Natural => "",
    };
    let marker = if pitch.octave < 0 { "," } else { "'" };
    let head = format!(
        "{}{accidental}{marker}",
        pitch.degree.to_digit(),
        marker = marker.repeat(pitch.octave.unsigned_abs() as usize)
    );
    let ties = if tie_fragments {
        Ties::TieFragments
    } else {
        Ties::Keep
    };
    reenter_head(source, abbreviation, ranges, &head, ties)
}

/// Turns the selected explicit notes in a written melodic part into rests,
/// keeping their written duration. A rest cannot be tied, so ties are dropped.
pub fn reenter_rest(source: &str, abbreviation: &str, ranges: &[ByteRange]) -> RangeEditResult {
    reenter_head(source, abbreviation, ranges, "0", Ties::Drop)
}

/// What a re-entered head does with the ties written after it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ties {
    Keep,
    /// Also tie each fragment to the next (a recorded onset written as untied rests).
    TieFragments,
    Drop,
}

fn reenter_head(
    source: &str,
    abbreviation: &str,
    ranges: &[ByteRange],
    head: &str,
    ties: Ties,
) -> RangeEditResult {
    let Ok(document) = crate::parser::parse(source, "input.poentaro", &[]) else {
        return RangeEditResult::unchanged(source);
    };
    let Some(track) = document
        .tracks
        .iter()
        .find_map(|ParsedTrack::Timed(track)| {
            (track.abbreviation == abbreviation && matches!(track.kind, PartKind::Notes))
                .then_some(track)
        })
    else {
        return RangeEditResult::unchanged(source);
    };

    let edits = track
        .measure_slots
        .iter()
        .filter_map(|slot| match slot {
            ParsedMeasureSlot::Real { events } => Some(events),
            ParsedMeasureSlot::EmptyNote { .. } => None,
        })
        .flatten()
        .filter(|event| {
            matches!(event.value, ScoreEvent::Note(_) | ScoreEvent::Rest(_))
                && overlaps_any(ranges, event.span)
        })
        .unique_by(|event| (event.span.start, event.span.end))
        .filter_map(|event| {
            let text = source.get(event.span.start..event.span.end)?;
            let chars = text.chars().collect_vec();
            let (_, end, _, _) = NoteHead::parse_head(&chars, 0, &event.span).ok()?;
            let suffix: String = chars
                .iter()
                .skip(end)
                .filter(|&&ch| !(matches!(ch, '\'' | ',') || ties == Ties::Drop && ch == '~'))
                .collect();
            let tie = if ties == Ties::TieFragments
                && ranges
                    .last()
                    .is_some_and(|range| event.span.start < range.start_byte as usize)
                && !suffix.contains('~')
            {
                "~"
            } else {
                ""
            };
            let replacement = format!("{head}{suffix}{tie}");
            (replacement != text).then_some(SourceEdit {
                span: event.span,
                replacement,
            })
        })
        .collect();
    RangeEditResult::from_edits(source, ranges, edits)
}

/// MIDI pitch of a pitch-entry key in the written measure and target part.
pub fn pitch_input_tone(
    source: &str,
    part: &str,
    measure_index: usize,
    pitch: &ReentryPitch,
) -> Option<u8> {
    use crate::ast::parsed::KeyChange;
    let score = crate::compile(source, "input.poentaro", &[]).ok()?;
    let measure = score.measures.get(measure_index)?;
    let octave_offset = measure
        .parts
        .iter()
        .find(|row| row.name().is_some_and(|name| name == part))
        .map_or(0, |row| row.slice().octave_offset);
    let key = score
        .measures
        .get(..=measure_index)?
        .iter()
        .rev()
        .find_map(|measure| measure.key.as_ref());
    Some(crate::sounding_pitch::resolve_midi_note_with_accidental(
        &pitch.degree,
        &pitch.accidental,
        pitch.octave.saturating_add(octave_offset),
        key.unwrap_or(&KeyChange::default()),
    ))
}

/// Make a temporary pitch playback source with the selected vocal part on piano.
pub fn pitch_input_playback_source(source: &str, part: &str) -> Option<String> {
    let document = crate::parser::parse(source, "input.poentaro", &[]).ok()?;
    let selected = document.declarations.iter().find(|declaration| {
        declaration.abbreviation == part && declaration.singing_voice.is_some()
    })?;
    super::update_part_declaration(
        source,
        part,
        &super::PartSettings {
            mode: super::PartMode::Notes,
            range_instrument: selected.range_instrument,
            range_lowest: selected.written_range.map(|range| range.lowest),
            range_highest: selected.written_range.map(|range| range.highest),
            program: Some(0),
            volume: selected.volume,
            octave_offset: selected.octave_offset,
        },
    )
}

#[cfg(test)]
#[path = "pitch_reentry_tests.rs"]
mod tests;
