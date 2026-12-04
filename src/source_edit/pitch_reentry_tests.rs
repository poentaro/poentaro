use super::*;
use crate::ast::parsed::NumberedPitch;

fn pitch(degree: NumberedPitch, accidental: Accidental, octave: i8) -> ReentryPitch {
    ReentryPitch {
        degree,
        accidental,
        octave,
    }
}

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
        &pitch(NumberedPitch::Six, Accidental::Natural, 1),
        false,
    );
    assert_eq!(result.source, source.replacen("2b,_ 0_", "6'_ 6'_", 1));
}

#[test]
fn a_sharp_is_written_after_the_digit_and_replaces_the_old_accidental() {
    let source = r#"parts ["Melody" [M] : notes],
score """
[M] 2b,_ 0_ 3 4 5
""",
"#;
    let start = source.find("2b,_").unwrap() as u32;
    let result = reenter_pitch(
        source,
        "M",
        &[ByteRange {
            start_byte: start,
            end_byte: start + 4,
        }],
        &pitch(NumberedPitch::Four, Accidental::Sharp, -1),
        false,
    );
    assert_eq!(result.source, source.replacen("2b,_", "4#,_", 1));
}

#[test]
fn a_key_tone_keeps_the_parts_octave_in_a_measure_without_the_part() {
    let source = r#"parts ["Melody" [M]: notes { octave: -1 }, "Bass" [B]: notes],
        score """
        [M] 1 2 3 4
        [B] 1 2 3 4

        [B] 1 2 3 4
        """,
        "#;
    let one = pitch(NumberedPitch::One, Accidental::Natural, 0);
    let tone = |measure| pitch_input_tone(source, "M", measure, &one);
    assert_eq!(tone(1), tone(0));
    assert_eq!(
        tone(0).map(|midi| midi + 12),
        pitch_input_tone(source, "B", 0, &one)
    );
    assert_eq!(
        tone(0).map(|midi| midi + 1),
        pitch_input_tone(
            source,
            "M",
            0,
            &pitch(NumberedPitch::One, Accidental::Sharp, 0)
        )
    );
}

#[test]
fn a_rest_keeps_the_duration_and_drops_the_octave_and_tie() {
    let source = r#"parts ["Melody" [M] : notes],
score """
[M] 2b,_~ 2,_ 3'. 4
""",
"#;
    let start = source.find("2b,_~").unwrap() as u32;
    let end = (source.find("3'.").unwrap() + 3) as u32;
    let result = reenter_rest(
        source,
        "M",
        &[ByteRange {
            start_byte: start,
            end_byte: end,
        }],
    );
    assert_eq!(
        result.source,
        source.replacen("2b,_~ 2,_ 3'.", "0_ 0_ 0.", 1)
    );
    crate::compile(&result.source, "input.poentaro", &[]).unwrap();
}
