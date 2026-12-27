use super::{describe_selection, ChordDescription, PitchDescription};
use crate::source_edit::ByteRange;

fn describe_in_c(token: &str) -> ChordDescription {
    let source = format!(
        r#"parts ["C": chords],

score """
    time=4/4 key=C4 bpm=120
    [C] {token} - - -
    """,
"#
    );
    let start = source.find(&format!("[C] {token}")).unwrap() + "[C] ".len();
    let range = ByteRange {
        start_byte: start as u32,
        end_byte: (start + token.len()) as u32,
    };
    match describe_selection(&source, &[range]) {
        Some(PitchDescription::Chord(chord)) => chord,
        other => panic!("{token}: expected a chord, got {other:?}"),
    }
}

struct ExpectedChord {
    token: &'static str,
    name: &'static str,
    tones: &'static str,
    has_guitar_diagram: bool,
}

const fn expected(
    token: &'static str,
    name: &'static str,
    tones: &'static str,
    has_guitar_diagram: bool,
) -> ExpectedChord {
    ExpectedChord {
        token,
        name,
        tones,
        has_guitar_diagram,
    }
}

#[test]
fn added_tone_chords_are_named_spelled_and_drawn() {
    [
        expected("16", "C6", "C E G A", true),
        expected("1m6", "Cm6", "C Eb G A", true),
        expected("169", "C6/9", "C E G A D", true),
        expected("1m69", "Cm6/9", "C Eb G A D", true),
        expected("1add2", "Cadd2", "C D E G", true),
        expected("1add4", "Cadd4", "C E F G", false),
        expected("1add9", "Cadd9", "C E G D", true),
        expected("1madd9", "Cmadd9", "C Eb G D", true),
        expected("1add11", "Cadd11", "C E G F", false),
        expected("1sus46", "C6sus4", "C F G A", false),
        expected("1sus2add9", "Csus2add9", "C D G", false),
    ]
    .into_iter()
    .for_each(|expected| {
        let chord = describe_in_c(expected.token);
        assert_eq!(chord.chord_name, expected.name);
        assert_eq!(chord.tone_names.join(" "), expected.tones);
        assert_eq!(
            !chord.guitar_diagram_svgs.is_empty(),
            expected.has_guitar_diagram,
            "{}",
            expected.token
        );
    });
}

#[test]
fn added_ninth_is_an_octave_above_the_second_on_the_keyboard() {
    let svg = describe_in_c("1add9").piano_diagram_svg;
    assert!(
        svg.contains(r#"data-piano-tones="1:0 3:4 5:7 9:14""#),
        "{svg}"
    );
}

#[test]
fn slash_bass_on_the_third_raises_only_the_root() {
    let svg = describe_in_c("1add9/3").piano_diagram_svg;
    assert!(svg.contains("3:0"), "{svg}");
    assert!(svg.contains("1:8"), "{svg}");
    assert!(svg.contains("9:10"), "{svg}");
}
