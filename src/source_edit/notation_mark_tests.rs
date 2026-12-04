use super::{add_notation_mark, ByteRange, NotationMark};

fn select(source: &str, text: &str) -> ByteRange {
    let start = source.find(text).unwrap();
    ByteRange {
        start_byte: start as u32,
        end_byte: (start + text.len()) as u32,
    }
}

const SCORE: &str = r#"metadata { title "Marks" },
parts ["Melody" [M]: notes],
score """
    bpm=100
    [M] 1^+2 r 0 2

    [M] 3 4 5 6
    """,
"#;

#[test]
fn fermata_preserves_timed_marks_and_skips_bare_repeat_atoms() {
    let range = select(SCORE, "1^+2 r 0 2");
    let result = add_notation_mark(SCORE, &[range], NotationMark::Fermata);
    assert!(result.source.contains("[M] 1^+2 r 0^ 2^"));
    let repeated = add_notation_mark(&result.source, &result.ranges, NotationMark::Fermata);
    assert_eq!(repeated.source, result.source);
    assert!(repeated.ranges.is_empty());
}

#[test]
fn accelerando_creates_a_directive_line_only_at_the_first_selected_measure() {
    let range = select(SCORE, "4 5");
    let result = add_notation_mark(SCORE, &[range], NotationMark::Accelerando);
    assert!(result.source.contains("tempo=accel:120/4\n    [M] 3 4 5 6"));
    assert!(!result.source.contains("tempo=accel:120/4 bpm=100"));
    let repeated = add_notation_mark(&result.source, &result.ranges, NotationMark::Ritardando);
    assert_eq!(repeated.source, result.source);
}

#[test]
fn crescendo_spans_multiple_measures_and_preserves_existing_hairpins() {
    let ranges = [select(SCORE, "0 2"), select(SCORE, "3 4")];
    let result = add_notation_mark(SCORE, &ranges, NotationMark::Crescendo);
    assert!(result
        .source
        .contains("[M] 1^+2 r !< 0 2\n\n    [M] 3 4 !end 5 6"));
    let repeated = add_notation_mark(&result.source, &result.ranges, NotationMark::Diminuendo);
    assert_eq!(repeated.source, result.source);
}
