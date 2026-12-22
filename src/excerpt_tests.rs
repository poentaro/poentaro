#![cfg(feature = "midi")]

use super::MeasureRangeSelection;
use crate::ast::grouped::Score;
use crate::ast::parsed::NoteName;

const SCORE: &str = "time=3/4 key=D4 bpm=72 label=\"Verse\"\n[M] 1 2 3\n\n[M] 4 5 6\n\nlabel=\"Chorus\" annotation=\"Softly\"\n[M] 7 1' 2'\n\n[M] 3' 2' 1'\n";

fn compile(sequence: Option<&str>) -> Score {
    let sequence = sequence.map_or(String::new(), |entries| format!("sequence [{entries}],\n"));
    let source =
        format!("parts [\"Melody\" [M]: notes],\n{sequence}score \"\"\"\n{SCORE}\"\"\",\n");
    crate::compile(&source, "test.poentaro", &[]).unwrap()
}

fn written(start: usize, end: usize) -> MeasureRangeSelection {
    MeasureRangeSelection {
        range: start..=end,
        extend_to_last_occurrence: false,
        respect_sequence: false,
        sequence_entry_ranges: None,
    }
}

#[test]
fn an_excerpt_keeps_only_the_selected_measures() {
    let excerpt = written(1, 2).excerpt(&compile(None)).unwrap().unwrap();

    assert_eq!(excerpt.measures.len(), 2);
    assert_eq!(excerpt.measures[1].label.as_deref(), Some("Chorus"));
    assert!(excerpt.sequence.is_none());
}

#[test]
fn an_excerpt_opens_with_the_key_time_and_tempo_in_force() {
    let excerpt = written(1, 2).excerpt(&compile(None)).unwrap().unwrap();
    let first = &excerpt.measures[0];

    assert_eq!(
        first
            .time_signature
            .as_ref()
            .map(|time| (time.numerator, time.denominator)),
        Some((3, 4))
    );
    assert_eq!(first.bpm, Some(72));
    assert_eq!(
        first.key.as_ref().map(|key| key.note.name.clone()),
        Some(NoteName::D)
    );
}

#[test]
fn an_excerpt_is_numbered_from_its_first_written_measure() {
    let excerpt = written(2, 3).excerpt(&compile(None)).unwrap().unwrap();

    assert_eq!(excerpt.first_measure_number, 3);
}

#[test]
fn a_selected_sequence_entry_is_cut_as_that_occurrence() {
    let score = compile(Some(r#"Verse, Chorus, Chorus SET { annotation "Again" }"#));
    let excerpt = MeasureRangeSelection {
        range: 2..=3,
        extend_to_last_occurrence: false,
        respect_sequence: true,
        sequence_entry_ranges: Some(vec![2..=2]),
    }
    .excerpt(&score)
    .unwrap()
    .unwrap();

    assert_eq!(excerpt.measures.len(), 2);
    assert_eq!(excerpt.measures[0].annotation.as_deref(), Some("Again"));
    assert_eq!(excerpt.first_measure_number, 3);
}

#[test]
fn cutting_without_an_excerpt_keeps_the_whole_score() {
    let score = super::cut(compile(None), None).unwrap();

    assert_eq!(score.measures.len(), 4);
    assert_eq!(score.first_measure_number, 1);
}

#[test]
fn an_excerpt_midi_plays_only_the_selected_notes() {
    let source = format!("parts [\"Melody\" [M]: notes],\nscore \"\"\"\n{SCORE}\"\"\",\n");
    let midi =
        crate::write_midi_excerpt_from_source(&source, "test.poentaro", &written(2, 2), None, &[])
            .unwrap();
    let smf = midly::Smf::parse(&midi).unwrap();
    let note_ons = smf
        .tracks
        .iter()
        .flatten()
        .filter(|event| {
            matches!(
                event.kind,
                midly::TrackEventKind::Midi {
                    message: midly::MidiMessage::NoteOn { vel, .. },
                    ..
                } if vel > 0
            )
        })
        .count();

    assert_eq!(note_ons, 3);
}
