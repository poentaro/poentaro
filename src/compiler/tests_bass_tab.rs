use crate::compiler::{compile, label_note_heads, CompileResult, ElementContent, NoteLabels};
use crate::compiler::{NoteHeadLabel, RestSymbol};
use itertools::Itertools;

fn compile_tab(source: &str) -> CompileResult {
    let doc = crate::parser::parse(source, "test", &[]).unwrap();
    let score = crate::grouper::group(doc).unwrap();
    label_note_heads(compile(&score), &score, NoteLabels::BassTab)
}

fn bass(score: &str) -> CompileResult {
    bass_part("notes", score)
}

fn bass_part(kind: &str, score: &str) -> CompileResult {
    compile_tab(&format!(
        "parts [\"Bass\" [B]: {kind}],\n\nscore \"\"\"\n{score}\n    \"\"\",\n"
    ))
}

fn contents(result: &CompileResult) -> impl Iterator<Item = &ElementContent> {
    result
        .blocks
        .iter()
        .flat_map(|block| &block.rows)
        .flat_map(|row| &row.elements)
        .map(|element| &element.content)
}

fn labels(result: &CompileResult) -> impl Iterator<Item = &NoteHeadLabel> {
    contents(result).filter_map(|content| match content {
        ElementContent::NoteHead { head_label, .. } => head_label.as_ref(),
        _ => None,
    })
}

/// Each note as its string and fret, e.g. `A3`, one off the neck marked `!`.
fn frets(result: &CompileResult) -> String {
    labels(result)
        .map(|label| {
            let mark = if label.unplayable { "!" } else { "" };
            format!("{mark}{:?}{}", label.bass_string.unwrap(), label.text)
        })
        .join(" ")
}

#[test]
fn open_strings_are_fret_zero() {
    let tab = bass("    key=E1 time=4/4\n    [B] 1 4 7b 3b'");
    assert_eq!(frets(&tab), "E0 A0 D0 G0");
}

#[test]
fn a_scale_stays_under_one_hand_position() {
    let tab = bass("    key=C2 time=4/4\n    [B] 1 2 3 4\n\n    [B] 5 6 7 1'");
    assert_eq!(frets(&tab), "A3 D0 D2 D3 G0 G2 G4 G5");
}

#[test]
fn a_note_is_played_where_the_hand_already_is() {
    // C3 alone sits at the lowest hand position that reaches it, but after
    // G♯3 at the 13th fret the hand stays up the neck.
    let alone = bass("    key=C2 time=4/4\n    [B] 1' - - -");
    let after_high_note = bass("    key=C2 time=4/4\n    [B] 5#' 1' 5#' 1'");
    assert_eq!(frets(&alone), "G5");
    assert_eq!(frets(&after_high_note), "G13 D10 G13 D10");
}

#[test]
fn one_high_bar_does_not_keep_the_rest_up_the_neck() {
    let low_bar = "[B] 3_ 3_ 2_ 2_ 3_ 3_ 2_ 2_";
    let tab = bass(&format!(
        "    key=C2 time=4/4\n    {low_bar}\n\n    [B] 5#' 5#' 5#' 5#'\n\n    {low_bar}"
    ));
    assert_eq!(
        frets(&tab),
        "D2 D2 D0 D0 D2 D2 D0 D0 G13 G13 G13 G13 D2 D2 D0 D0 D2 D2 D0 D0"
    );
}

#[test]
fn a_tied_note_keeps_its_fret_across_a_key_change() {
    let tab = bass("    key=C2 time=4/4\n    [B] 5#' 5#' 5#' 1'~\n\n    key=D2\n    [B] 7b - 1 1");
    let frets = frets(&tab);
    let (before, after) = (frets.split(' ').nth(3), frets.split(' ').nth(4));
    assert_eq!(before, after, "{frets}");
}

#[test]
fn dashes_stay_on_the_string_of_the_note_they_extend() {
    let tab = bass("    key=C2 time=4/4\n    [B] 1 - 5 -\n\n    [B] 0 - 1 -");
    let strings = contents(&tab)
        .filter_map(|content| match content {
            ElementContent::NoteDash { bass_string, .. } => Some(*bass_string),
            _ => None,
        })
        .map(|string| string.map_or("rest".to_string(), |string| format!("{string:?}")))
        .join(" ");
    assert_eq!(strings, "A G rest A");
}

#[test]
fn a_pitch_off_the_neck_is_unplayable_and_does_not_move_the_hand() {
    let tab = bass("    key=C2 time=4/4\n    [B] 1 1, 1''' 1");
    assert_eq!(frets(&tab), "A3 !E-4 !G29 A3");
}

#[test]
fn a_part_transposed_by_octaves_is_tabbed_as_it_sounds() {
    let tab = bass_part(
        "notes { octave -2 }",
        "    key=C4 time=4/4\n    [B] 1 2 3 4",
    );
    assert_eq!(frets(&tab), "A3 D0 D2 D3");
}

#[test]
fn octave_dots_are_dropped_since_the_fret_gives_the_octave() {
    let tab = bass("    key=C2 time=4/4\n    [B] 6, 1 1' 0");
    assert!(contents(&tab).all(
        |content| !matches!(content, ElementContent::NoteHead { octave, .. } if *octave != 0)
    ));
}

#[test]
fn rests_are_rest_signs_since_zero_is_an_open_string() {
    let tab = bass("    key=C2 time=4/4\n    [B] 1 0 2 0_ 1_");
    let symbols = contents(&tab)
        .filter_map(|content| match content {
            ElementContent::Rest { symbol, .. } => Some(*symbol),
            _ => None,
        })
        .collect_vec();
    assert_eq!(symbols, [RestSymbol::QuarterRest; 2]);
}
