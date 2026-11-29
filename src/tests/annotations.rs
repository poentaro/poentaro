use super::*;
use crate::mei_export::ClefChoice;

const ANNOTATION: &str = r#"annotation="Listen  & enter! 听""#;
const SOURCE: &str = r#"
parts ["Melody" [M]: notes],
sequence [Verse],
score """
    label="Verse"
    [M] 1 2 3 4

    annotation="Listen  & enter! 听"
    [M] 5 6 7 1

    [M] 1 2 3 4
    """,
"#;

#[test]
fn annotation_is_local_to_its_measure_and_preserves_literal_text_in_exports() {
    let score = compile(SOURCE, "annotation.poentaro", &[]).unwrap();
    assert_eq!(score.measures.len(), 3);
    assert_eq!(score.measures[0].label.as_deref(), Some("Verse"));
    assert_eq!(
        score.measures[1].annotation.as_deref(),
        Some("Listen  & enter! 听")
    );
    assert!(score.measures[1].label.is_none());
    assert!(score.measures[2].annotation.is_none());

    let svg = render_svgs(&score).unwrap().concat();
    assert_eq!(svg.matches(">Listen  &amp; enter! 听</text>").count(), 1);
    assert!(svg.contains(r#"xml:space="preserve""#));

    let mei = mei_export::score_to_mei(&score, &Default::default(), ClefChoice::Automatic);
    let second_measure = mei.mei.split_once("xml:id=\"measure-1\"").unwrap().1;
    assert!(second_measure
        .split_once("</measure>")
        .unwrap()
        .0
        .contains(">Listen  &amp; enter! 听</dir>"));
}

#[test]
fn annotation_leaves_midi_bytes_unchanged() {
    let annotated = compile(SOURCE, "annotation.poentaro", &[]).unwrap();
    let plain = compile(&SOURCE.replace(ANNOTATION, ""), "plain.poentaro", &[]).unwrap();
    assert_eq!(
        midi::write_midi(&annotated).unwrap(),
        midi::write_midi(&plain).unwrap()
    );
}

#[test]
fn annotated_rest_remains_visible_inside_a_run_of_rests() {
    let source = SOURCE
        .replace("[M] 5 6 7 1", "[M] 0 0 0 0")
        .replace("[M] 1 2 3 4", "[M] 0 0 0 0");
    let svg = render_svgs(&compile(&source, "rests.poentaro", &[]).unwrap())
        .unwrap()
        .concat();
    assert!(svg.contains(">Listen  &amp; enter! 听</text>"));
}
