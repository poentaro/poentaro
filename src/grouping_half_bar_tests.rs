//! Which spellings cross the 4/4 half-bar boundary (beat 3) in a way that
//! obscures it, decided by where each note starts and ends.

use itertools::Itertools;

fn half_bar_warning_count(notes_line: &str) -> usize {
    half_bar_warning_count_in_measures(&[notes_line])
}

fn half_bar_warning_count_in_measures(measures: &[&str]) -> usize {
    let body = measures
        .iter()
        .map(|notes_line| format!("    [Melody] {notes_line}\n"))
        .join("\n");
    let input = format!(
        r#"metadata {{ title "t", author "a" }},

parts ["Melody": notes],

score """
    time=4/4 key=C4 bpm=120
{body}    """,
"#
    );
    crate::render_svgs_from_source(&input, "test.poentaro", &[])
        .unwrap()
        .diagnostics
        .iter()
        .filter(|e| e.message().contains("half-bar boundary"))
        .count()
}

#[test]
fn accepts_dotted_half_from_beat_two_to_end_of_bar() {
    assert_eq!(half_bar_warning_count("3 5--"), 0);
    assert_eq!(half_bar_warning_count("5, 1--"), 0);
}

#[test]
fn accepts_dotted_half_from_beat_two_tied_into_next_bar() {
    assert_eq!(
        half_bar_warning_count_in_measures(&["3 5~--", "5 - - -"]),
        0
    );
    assert_eq!(
        half_bar_warning_count_in_measures(&["5, 1~--", "1 - - -"]),
        0
    );
}

#[test]
fn accepts_quarter_half_quarter_syncopation() {
    assert_eq!(half_bar_warning_count("1 5- 5"), 0);
    assert_eq!(half_bar_warning_count("15-5"), 0);
    assert_eq!(half_bar_warning_count("25-5"), 0);
}

#[test]
fn accepts_half_from_beat_two_followed_by_eighths() {
    assert_eq!(half_bar_warning_count("1 2- 3_ 4_"), 0);
    assert_eq!(half_bar_warning_count("1 2- 0_ 0_"), 0);
}

#[test]
fn warns_on_half_starting_off_the_beat() {
    assert_eq!(half_bar_warning_count("1_ 2- 3_ 4"), 1);
}

#[test]
fn warns_on_dotted_quarter_starting_off_the_beat() {
    assert_eq!(half_bar_warning_count("1. 2. 3_ 4_"), 1);
}

#[test]
fn warns_on_dotted_quarter_from_beat_two() {
    // Ends between beats 3 and 4, so beat 3 is hidden.
    assert_eq!(half_bar_warning_count("1 2. 3_ 4"), 1);
}

#[test]
fn warns_on_half_rest_from_beat_two() {
    assert_eq!(half_bar_warning_count("1 0- 0_ 0_"), 1);
}
