use crate::compile;

use super::note_timings_seconds;

const SEQUENCE: &str = include_str!("../../demo/09-sequence.poentaro");

/// `(measure_index, sequence_entry_index)` of each soprano note, in
/// playback order.
fn soprano_measures(source: &str) -> Vec<(usize, Option<usize>)> {
    let score = compile(source, "measures.poentaro", &[]).unwrap();
    note_timings_seconds(&score, None, None)
        .unwrap()
        .iter()
        .filter(|timing| timing.source_part_index == 0)
        .map(|timing| (timing.measure_index, timing.sequence_entry_index))
        .collect()
}

#[test]
fn each_note_timing_names_the_written_measure_it_starts_in() {
    let verse = [(0, Some(0)); 4];
    let first_chorus = [(1, Some(1)); 4];
    let second_chorus = [(1, Some(2)); 4];
    assert_eq!(
        soprano_measures(SEQUENCE),
        [&verse[..], &first_chorus[..], &second_chorus[..]].concat()
    );
}

#[test]
fn a_note_tied_over_the_bar_line_keeps_the_measure_it_starts_in() {
    let source = r#"parts ["Soprano" [S]: notes],

score """
    [S] 1 2 3 4~

    [S] 4 5 6 7
    """,
"#;
    let measures: Vec<usize> = soprano_measures(source)
        .into_iter()
        .map(|(measure, _)| measure)
        .collect();
    assert_eq!(measures, [0, 0, 0, 0, 1, 1, 1]);
}
