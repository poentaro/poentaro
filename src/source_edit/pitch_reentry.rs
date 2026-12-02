use super::range_edit::{overlaps_any, ByteRange, RangeEditResult, SourceEdit};
use crate::ast::parsed::{NumberedPitch, ParsedMeasureSlot, ParsedTrack, PartKind, ScoreEvent};
use crate::parser::score::timed_parser::{NoteHead, TimedUnitHead};
use itertools::Itertools;

/// Replaces the pitch heads of selected explicit notes and rests in a
/// written melodic part. Duration, grouping, and articulation suffixes
/// retain their original spelling. Repeat atoms inherit their anchor pitch.
pub fn reenter_pitch(
    source: &str,
    abbreviation: &str,
    ranges: &[ByteRange],
    pitch: &NumberedPitch,
    octave: i8,
    tie_fragments: bool,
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

    let marker = if octave < 0 { "," } else { "'" };
    let head = format!(
        "{}{marker}",
        pitch.to_digit(),
        marker = marker.repeat(octave.unsigned_abs() as usize)
    );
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
                .filter(|&&ch| !matches!(ch, '\'' | ','))
                .collect();
            let tie = if tie_fragments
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
    degree: &NumberedPitch,
    octave: i8,
) -> Option<u8> {
    use crate::ast::parsed::{Accidental, KeyChange};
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
        degree,
        &Accidental::Natural,
        octave.saturating_add(octave_offset),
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
mod tests {
    use super::*;

    #[test]
    fn pitch_playback_uses_piano_for_only_the_selected_vocal_part() {
        let source = r#"parts [
            "Melody" [M]: notes { instrument: soprano, sound: chimera soprano, octave: -1 },
            "Other" [O]: notes { sound: chimera tenor },
            "Bass" [B]: notes { sound: 32 },
        ],
        score """
        [M] 1 2 3 4
        [O] 1 2 3 4
        [B] 1 2 3 4
        """,
        "#;
        assert!(pitch_input_playback_source(source, "B").is_none());
        let playback = pitch_input_playback_source(source, "M").unwrap();
        let document = crate::parser::parse(&playback, "input.poentaro", &[]).unwrap();
        let melody = document
            .declarations
            .iter()
            .find(|part| part.abbreviation == "M")
            .unwrap();
        let other = document
            .declarations
            .iter()
            .find(|part| part.abbreviation == "O")
            .unwrap();
        assert_eq!(melody.soundfont.0, 0);
        assert_eq!(melody.octave_offset, -1);
        assert!(melody.singing_voice.is_none());
        assert!(other.singing_voice.is_some());
    }

    #[test]
    fn changes_pitches_and_rests_without_changing_duration() {
        let source = r#"metadata { title "t", author "a" },
parts ["Melody" [M] : notes, "Other" [O] : notes],
score """
time=4/4 key=C4 bpm=120
[M] 2b,_ 0_ 3 4 5
[O] 2b,_ 0_ 3 4 5
""",
"#;
        let start = source.find("2b,_").unwrap() as u32;
        let result = reenter_pitch(
            source,
            "M",
            &[ByteRange {
                start_byte: start,
                end_byte: start + 7,
            }],
            &NumberedPitch::Six,
            1,
            false,
        );
        assert_eq!(result.source, source.replacen("2b,_ 0_", "6'_ 6'_", 1));
    }
}
