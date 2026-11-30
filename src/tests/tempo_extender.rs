use super::*;
use crate::ast::grouped::TempoExtender;
use crate::midi::write_midi;

fn source(tempo: &str, second_directives: &str) -> String {
    format!(
        r#"
parts ["Melody" [M]: notes],
score """
    bpm=120 {tempo}
    [M] 1 2 3 4

    {second_directives}
    [M] 5 4 3 2

    [M] 1 2 3 4
    """,
"#
    )
}

fn extenders(source: &str) -> Vec<Option<TempoExtender>> {
    let score = compile(source, "tempo.poentaro", &[]).unwrap();
    assert!(collect_measure_diagnostics(&score).is_empty());
    score.measures.iter().map(|m| m.tempo_extender).collect()
}

fn dot_count(source: &str) -> usize {
    let score = compile(source, "tempo.poentaro", &[]).unwrap();
    render_svgs(&score)
        .unwrap()
        .concat()
        .matches("<circle")
        .count()
}

#[test]
fn extender_runs_from_the_marking_to_the_end_of_the_change() {
    assert_eq!(
        extenders(&source("tempo=rit:80/10...", "")),
        vec![
            Some(TempoExtender {
                starts_with_marking: true,
                end_fraction: None,
            }),
            Some(TempoExtender {
                starts_with_marking: false,
                end_fraction: None,
            }),
            Some(TempoExtender {
                starts_with_marking: false,
                end_fraction: Some(0.5),
            }),
        ]
    );
}

#[test]
fn a_new_bpm_or_a_tempo_ends_the_extender() {
    for interruption in ["bpm=90", "tempo=a-tempo"] {
        assert_eq!(
            extenders(&source("tempo=rit:80/12...", interruption)),
            vec![
                Some(TempoExtender {
                    starts_with_marking: true,
                    end_fraction: None,
                }),
                None,
                None,
            ],
            "{interruption}"
        );
    }
}

#[test]
fn custom_marking_and_extender_render_without_changing_playback() {
    let plain = source("tempo=rit:80/10", "");
    let worded = source(r#"tempo=rit:80/10:"poco rit."..."#, "");
    let svg = render_svgs(&compile(&worded, "tempo.poentaro", &[]).unwrap())
        .unwrap()
        .concat();
    assert!(svg.contains(">poco rit.</text>"));
    assert!(!svg.contains(">rit.</text>"));
    assert_eq!(dot_count(&plain), 0);
    assert!(dot_count(&worded) > 20);
    assert!(dot_count(&source(r#"tempo=rit:80/10:"poco rit.""#, "")) == 0);

    let midi = |source: &str| write_midi(&compile(source, "tempo.poentaro", &[]).unwrap()).unwrap();
    assert_eq!(midi(&plain), midi(&worded));
}

#[test]
fn malformed_tempo_markings_report_diagnostics() {
    for invalid in [
        r#"tempo=rit:80/8:"""#,
        "tempo=rit:80/8:poco",
        r#"tempo=rit:80/8:"poco"x"#,
        "tempo=a-tempo...",
    ] {
        let score = compile(&source(invalid, ""), "tempo.poentaro", &[]).unwrap();
        assert!(!collect_measure_diagnostics(&score).is_empty(), "{invalid}");
    }
}
