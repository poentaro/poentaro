use super::*;

#[test]
fn added_tone_chords_play_the_added_tones() {
    struct Expected {
        token: &'static str,
        keys: Vec<u8>,
    }
    [
        Expected {
            token: "1add9",
            keys: vec![48, 60, 64, 67, 74],
        },
        Expected {
            token: "16",
            keys: vec![48, 60, 64, 67, 69],
        },
        Expected {
            token: "169",
            keys: vec![48, 60, 64, 67, 69, 74],
        },
    ]
    .into_iter()
    .for_each(|expected| {
        let input = format!(
            r#"parts ["C": chords],

score """
    time=4/4 key=C4 bpm=120
    [C] {}
    """,
"#,
            expected.token
        );
        let doc = crate::parser::parse(&input, "test", &[]).unwrap();
        let score = crate::grouper::group(doc).unwrap();
        assert_eq!(
            note_on_keys(&write_midi(&score).unwrap()),
            expected.keys,
            "{}",
            expected.token
        );
    });
}
