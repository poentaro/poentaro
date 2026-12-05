//! `SET { bpm, tempo, key, label, barline, break, ... }` changes one
//! occurrence of a section as if written on its directive line, and the
//! occurrence after it plays the score's directives again.

use crate::ast::grouped::{MultiPartMeasure, Score};
use crate::ast::parsed::{Accidental, BarLineKind, NoteName};
use crate::error::Diagnostic;
use crate::midi::expand_navigation;

const SCORE: &str =
    "time=2/4 key=C4 bpm=60 label=\"Verse\"\n[M] 1 2\n\nlabel=\"Chorus\"\n[M] 3 4\n\n[M] 5 6\n";

fn compile(sequence: &str) -> Score {
    let source = format!(
        "parts [\"Melody\" [M]: notes, \"Rest\" [R]: notes],\nsequence [{sequence}],\nscore \"\"\"\n{SCORE}\"\"\",\n"
    );
    crate::compile(&source, "test.poentaro", &[]).expect("compiles")
}

fn expanded(sequence: &str) -> Vec<MultiPartMeasure> {
    expand_navigation(&compile(sequence))
        .expect("expands")
        .measures
}

fn errors(sequence: &str) -> Vec<String> {
    compile(sequence)
        .document_diagnostics
        .iter()
        .filter_map(|diagnostic| match diagnostic {
            Diagnostic::Error(error) => Some(error.message()),
            Diagnostic::Warning(_) => None,
        })
        .collect()
}

fn key_names(measures: &[MultiPartMeasure]) -> Vec<Option<(NoteName, Accidental)>> {
    measures
        .iter()
        .map(|measure| {
            measure
                .key
                .as_ref()
                .map(|key| (key.note.name.clone(), key.note.accidental.clone()))
        })
        .collect()
}

#[test]
fn bpm_holds_for_the_occurrence_and_the_next_plays_the_scores() {
    let bpms = expanded("Chorus SET { bpm 80 }, Chorus")
        .iter()
        .map(|measure| measure.bpm)
        .collect::<Vec<_>>();
    assert_eq!(bpms, [Some(80), None, Some(60), Some(60)]);
    assert_eq!(errors("Chorus SET { bpm 80 }, Chorus"), [] as [String; 0]);
}

#[test]
fn a_key_shift_counts_from_the_key_in_effect() {
    let keys = key_names(&expanded("Chorus SET { key: + 2 }, Chorus"));
    assert_eq!(keys[0], Some((NoteName::D, Accidental::Natural)));
    assert_eq!(keys[2], Some((NoteName::C, Accidental::Natural)));
}

#[test]
fn a_key_name_is_written_as_in_the_score() {
    let keys = key_names(&expanded(r#"Chorus SET { key "Bb4" }"#));
    assert_eq!(keys[0], Some((NoteName::B, Accidental::Flat)));
}

#[test]
fn an_invalid_key_is_an_error_and_the_score_key_plays() {
    assert_eq!(
        errors(r#"Chorus SET { key "H4" }"#),
        ["invalid note name: 'H'"]
    );
    let keys = key_names(&expanded(r#"Chorus SET { key "H4" }"#));
    assert_eq!(keys[0], Some((NoteName::C, Accidental::Natural)));
}

#[test]
fn a_tempo_ramp_plays_in_the_occurrence_with_its_marking() {
    let measures = expanded(r#"Chorus SET { tempo "rit:40/4" }, Chorus"#);
    assert!(measures[0].playback_tempo.is_some());
    assert_eq!(measures[0].annotation.as_deref(), Some("rit."));
    assert!(measures[2].playback_tempo.is_none());
    assert_eq!(measures[2].bpm, Some(60));
    assert_eq!(measures[2].annotation, None);
}

#[test]
fn a_tempo_the_score_would_reject_is_reported() {
    assert_eq!(
        errors(r#"Chorus SET { tempo "rit:80/4" }"#),
        ["rit. needs a target below the current BPM"]
    );
}

#[test]
fn a_tempo_not_written_as_in_the_score_is_an_error() {
    assert_eq!(
        errors(r#"Chorus SET { tempo "slower" }"#),
        ["a tempo is written as in the score, like \"rit:80/8\" or \"accel:144/4...\""]
    );
}

#[test]
fn a_label_renames_the_occurrence() {
    let labels = expanded(r#"Chorus, Chorus SET { label "Last chorus" }"#)
        .into_iter()
        .map(|measure| measure.label)
        .collect::<Vec<_>>();
    assert_eq!(
        labels,
        [
            Some("Chorus".to_owned()),
            None,
            Some("Last chorus".to_owned()),
            None
        ]
    );
}

#[test]
fn a_barline_closes_the_occurrences_last_measure() {
    let bar_lines = expanded("Chorus SET { barline: final }, Chorus")
        .iter()
        .map(|measure| measure.closing_bar_line)
        .collect::<Vec<_>>();
    assert_eq!(
        bar_lines,
        [
            BarLineKind::Single,
            BarLineKind::Final,
            BarLineKind::Single,
            BarLineKind::Single
        ]
    );
}

#[test]
fn layout_flags_hold_for_the_occurrence_only() {
    let measures = expanded(
        "Chorus SET { break: yes, hide resting parts: no, merge duplicate measures across parts: no }, Chorus",
    );
    let flags = measures
        .iter()
        .map(|measure| {
            (
                measure.system_break,
                measure.hide_resting_parts,
                measure.merge_duplicate_measures_across_parts,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        flags,
        [
            (true, false, false),
            (false, false, false),
            (false, true, true),
            (false, true, true)
        ]
    );
}
