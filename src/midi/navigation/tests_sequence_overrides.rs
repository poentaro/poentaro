//! `sequence [Chorus, Chorus SET { annotation "…" }]` changes the
//! annotation of one occurrence in the expanded order, and nothing else.

use crate::ast::grouped::Score;
use crate::error::Diagnostic;
use crate::midi::expand_navigation;

const SCORE: &str = "time=2/4 key=C4 bpm=60 label=\"Verse\"\n[M] 1 2\n\nlabel=\"Chorus\" annotation=\"Softly\"\n[M] 3 4\n\n[M] 5 6\n";

fn compile(sequence: &str) -> Score {
    let source = format!(
        "parts [\"Melody\" [M]: notes],\nsequence [{sequence}],\nscore \"\"\"\n{SCORE}\"\"\",\n"
    );
    crate::compile(&source, "test.poentaro", &[]).expect("compiles")
}

fn expanded_annotations(sequence: &str) -> Vec<Option<String>> {
    expand_navigation(&compile(sequence))
        .expect("expands")
        .measures
        .into_iter()
        .map(|measure| measure.annotation)
        .collect()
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

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn an_override_replaces_the_annotation_of_that_occurrence_only() {
    assert_eq!(
        expanded_annotations(r#"Verse, Chorus, Verse, Chorus SET { annotation "Key change" }"#),
        [None, some("Softly"), None, None, some("Key change"), None]
    );
}

#[test]
fn an_override_adds_an_annotation_where_the_score_has_none() {
    assert_eq!(
        expanded_annotations(r#"Verse SET { annotation "Last time" }, Verse"#),
        [some("Last time"), None]
    );
}

#[test]
fn an_override_follows_without_only_and_with() {
    assert_eq!(
        expanded_annotations(
            r#"Chorus WITHOUT [M] SET { annotation "a" }, Chorus ONLY [M] SET { annotation "b" }, Chorus WITH [M] 1 SET { annotation "c" }"#
        ),
        [some("a"), None, some("b"), None, some("c"), None]
    );
}

#[test]
fn the_written_order_keeps_the_scores_annotation() {
    let score = compile(r#"Chorus SET { annotation "Key change" }"#);
    let annotations = score
        .measures
        .iter()
        .map(|measure| measure.annotation.clone())
        .collect::<Vec<_>>();
    assert_eq!(annotations, [None, some("Softly"), None]);
}

#[test]
fn an_unknown_field_is_an_error_and_the_entry_still_plays() {
    let sequence = r#"Verse, Chorus SET { colour "red", annotation "Loud" }"#;
    assert_eq!(
        errors(sequence),
        ["found the word `colour`; expected the word `annotation`, `label`, `bpm`, `tempo`, `key`, `barline`, `break`, `merge duplicate measures across parts` or `hide resting parts`"]
    );
    assert_eq!(expanded_annotations(sequence), [None, some("Loud"), None]);
}

#[test]
fn a_repeated_field_is_an_error_and_the_first_wins() {
    let sequence = r#"Chorus SET { annotation "first", annotation "second" }"#;
    assert_eq!(
        errors(sequence),
        ["`annotation` is already set for this entry"]
    );
    assert_eq!(expanded_annotations(sequence), [some("first"), None]);
}

#[test]
fn an_empty_annotation_is_an_error_and_keeps_the_scores() {
    let sequence = r#"Chorus SET { annotation "" }"#;
    assert_eq!(errors(sequence), ["an annotation needs text"]);
    assert_eq!(expanded_annotations(sequence), [some("Softly"), None]);
}
