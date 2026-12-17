use super::*;

/// The Tenor rests for measures 1-2, 4-5 and 7-8 of 8 while the Violin plays
/// on; 3/4 at 60 bpm, so a measure lasts 3 s and a beat 1 s.
const SOURCE: &str = r#"metadata { title "t", author "a" },

parts ["Violin" [V]: notes, "Tenor" [T]: notes],

score """
    time=3/4 key=C4 bpm=60
    [V] 1 1 1

    [V] 1 1 1

    [V] 1 1 1
    [T] 1 2 3

    [V] 1 1 1

    [V] 1 1 1

    [V] 1 1 1
    [T] 5--

    [V] 1 1 1

    [V] 1 1 1
    """,
"#;

fn timeline_of(source: &str, shown: &[&str]) -> PracticeTimeline {
    let score = crate::compile(source, "test.poentaro", &[]).unwrap();
    let shown = shown.iter().map(ToString::to_string).collect_vec();
    practice_timeline(&score, Some(&shown), None).unwrap()
}

#[test]
fn each_long_rest_of_the_shown_parts_becomes_a_count_in() {
    let timeline = timeline_of(SOURCE, &["T"]);
    assert_eq!(
        timeline.count_ins,
        vec![
            CountIn {
                from_s: 0.0,
                to_s: 6.0,
                beat_s: 1.0
            },
            CountIn {
                from_s: 9.0,
                to_s: 15.0,
                beat_s: 1.0
            },
        ]
    );
}

#[test]
fn a_closing_rest_ends_the_video() {
    assert_eq!(timeline_of(SOURCE, &["T"]).end_s, 18.0);
}

#[test]
fn a_score_that_starts_at_once_still_gets_a_count_in() {
    let timeline = timeline_of(SOURCE, &["V", "T"]);
    assert_eq!(
        timeline.count_ins,
        vec![CountIn {
            from_s: 0.0,
            to_s: 0.0,
            beat_s: 1.0
        }]
    );
    assert_eq!(timeline.end_s, 24.0);
}

#[test]
fn a_single_resting_measure_is_kept() {
    let source = SOURCE.replacen("    [V] 1 1 1\n\n    [V] 1 1 1\n\n", "    [V] 1 1 1\n\n", 1);
    let timeline = timeline_of(&source, &["T"]);
    assert_eq!(timeline.count_ins.first().unwrap().to_s, 0.0);
}

#[test]
fn a_count_in_beats_at_the_tempo_it_leads_into() {
    let source = SOURCE.replacen(
        "    [V] 1 1 1\n    [T] 5--",
        "    bpm=120\n    [V] 1 1 1\n    [T] 5--",
        1,
    );
    let timeline = timeline_of(&source, &["T"]);
    let beats = timeline
        .count_ins
        .iter()
        .map(|count_in| count_in.beat_s)
        .collect_vec();
    assert_eq!(beats, vec![1.0, 0.5]);
}

#[test]
fn a_score_of_only_rests_is_not_cut() {
    let source = SOURCE.replace("1 2 3", "0 0 0").replace("5--", "0 0 0");
    let timeline = timeline_of(&source, &["T"]);
    assert_eq!(timeline.count_ins.len(), 1);
    assert_eq!(timeline.end_s, 24.0);
}

#[test]
fn a_hold_in_a_hidden_part_delays_the_shown_notes() {
    let held = SOURCE.replacen(
        "    [V] 1 1 1\n    [T] 1 2 3",
        "    [V] 1 1 1^+2\n    [T] 1 2 3",
        1,
    );
    assert_eq!(
        timeline_of(&held, &["T"]).end_s,
        timeline_of(SOURCE, &["T"]).end_s + 2.0
    );
}
