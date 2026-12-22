//! The bass tab view's MEI: four strings, each note a string and fret.

use super::{score_to_mei, ClefChoice};
use itertools::Itertools;
use std::collections::HashMap;

fn bass_tab(score: &str) -> String {
    let source = format!("parts [\"Bass\" [B]: notes],\n\nscore \"\"\"\n{score}\n    \"\"\",\n");
    let doc = crate::parser::parse(&source, "test.poentaro", &[]).unwrap();
    let score = crate::grouper::group(doc).unwrap();
    score_to_mei(&score, &HashMap::new(), ClefChoice::BassTab).mei
}

/// The value of `name` in the MEI attributes `text`.
fn attribute<'a>(text: &'a str, name: &str) -> &'a str {
    text.split_once(&format!("{name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value)
        .unwrap_or_default()
}

/// Each note as its string's name and its fret, e.g. `A3`.
fn frets(mei: &str) -> String {
    mei.split("<note ")
        .skip(1)
        .map(|note| {
            let string = match attribute(note, "tab.course") {
                "1" => "G",
                "2" => "D",
                "3" => "A",
                "4" => "E",
                other => panic!("no string {other:?} in {note}"),
            };
            format!("{string}{}", attribute(note, "tab.fret"))
        })
        .join(" ")
}

#[test]
fn every_staff_is_four_strings_with_a_tab_clef() {
    let mei = bass_tab("    key=C2 time=4/4\n    [B] 1 2 3 4");
    assert!(
        mei.contains(r#"<staffDef n="1" lines="4" notationtype="tab.guitar" clef.shape="TAB">"#),
        "{mei}"
    );
    assert!(!mei.contains("pname="), "{mei}");
}

#[test]
fn open_strings_are_fret_zero() {
    let mei = bass_tab("    key=E1 time=4/4\n    [B] 1 4 7b 3b'");
    assert_eq!(frets(&mei), "E0 A0 D0 G0");
}

#[test]
fn a_scale_stays_under_one_hand_position() {
    let mei = bass_tab("    key=C2 time=4/4\n    [B] 1 2 3 4\n\n    [B] 5 6 7 1'");
    assert_eq!(frets(&mei), "A3 D0 D2 D3 G0 G2 G4 G5");
}

#[test]
fn a_note_is_played_where_the_hand_already_is() {
    // C3 alone sits at the lowest hand position that reaches it, but after
    // G♯3 at the 13th fret the hand stays up the neck.
    let alone = bass_tab("    key=C2 time=4/4\n    [B] 1' - - -");
    let after_high_note = bass_tab("    key=C2 time=4/4\n    [B] 5#' 1' 5#' 1'");
    assert_eq!(frets(&alone).split(' ').next(), Some("G5"));
    assert_eq!(frets(&after_high_note), "G13 D10 G13 D10");
}

#[test]
fn one_high_bar_does_not_keep_the_rest_up_the_neck() {
    let low_bar = "[B] 3 3 2 2 3 3 2 2"
        .replace(' ', "_ ")
        .replace("[B]_", "[B]")
        + "_";
    let mei = bass_tab(&format!(
        "    key=C2 time=4/4\n    {low_bar}\n\n    [B] 5#' 5#' 5#' 5#'\n\n    {low_bar}"
    ));
    assert_eq!(
        frets(&mei),
        "D2 D2 D0 D0 D2 D2 D0 D0 G13 G13 G13 G13 D2 D2 D0 D0 D2 D2 D0 D0"
    );
}

#[test]
fn a_tied_note_keeps_its_fret_across_a_key_change() {
    let mei =
        bass_tab("    key=C2 time=4/4\n    [B] 5#' 5#' 5#' 1'~\n\n    key=D2\n    [B] 7b - 1 1");
    let frets = frets(&mei);
    let (before, after) = (frets.split(' ').nth(3), frets.split(' ').nth(4));
    assert_eq!(before, after, "{frets}");
}

#[test]
fn a_note_carries_its_length_on_its_tab_group() {
    let mei = bass_tab("    key=C2 time=4/4\n    [B] 1. 2_ 3_ 4_ 5");
    assert!(
        mei.contains(r#"<tabGrp dur="4" dots="1"><tabDurSym/><note "#),
        "{mei}"
    );
    assert!(
        mei.contains(r#"<beam><tabGrp dur="8"><tabDurSym/>"#),
        "{mei}"
    );
}

#[test]
fn a_pitch_off_the_neck_is_red_and_does_not_move_the_hand() {
    let mei = bass_tab("    key=C2 time=4/4\n    [B] 1 1, 1''' 1");
    assert_eq!(frets(&mei), "A3 E-4 G29 A3");
    assert_eq!(mei.matches(r##"color="#d32f2f""##).count(), 2, "{mei}");
}

#[test]
fn accents_are_written_over_the_stems() {
    let mei = bass_tab("    key=C2 time=4/4\n    [B] 1 2> 3 4");
    assert!(!mei.contains("artic="), "{mei}");
    assert!(
        mei.contains(r#"<dir staff="1" tstamp="2" place="above">"#),
        "{mei}"
    );
}

#[test]
fn lyrics_hang_on_the_tab_notes() {
    let source = "parts [\"Bass\" [B]: notes, \"Words\" [L]: lyrics [B]],\n\nscore \"\"\"\n    key=C2 time=2/4\n    [B] 1 2\n    [L] la lu\n    \"\"\",\n";
    let doc = crate::parser::parse(source, "test.poentaro", &[]).unwrap();
    let score = crate::grouper::group(doc).unwrap();
    let mei = score_to_mei(&score, &HashMap::new(), ClefChoice::BassTab).mei;
    assert_eq!(frets(&mei), "A3 D0");
    assert!(
        mei.contains(r#"<syl>la</syl></verse></note></tabGrp>"#),
        "{mei}"
    );
}
