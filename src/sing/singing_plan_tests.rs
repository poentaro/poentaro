use super::{singing_plan, Voice};

fn plan_of(parts: &str) -> super::SingingPlan {
    let source = format!(
        "parts [{parts}],\nscore \"\"\"\ntime=2/4 key=C4 bpm=60\n[S] 1 2\n[A] 1 2\n[w] 我 们\n\"\"\",\n"
    );
    let score = crate::compile(&source, "test.poentaro", &[]).expect("compiles");
    singing_plan(&score, 44_100).expect("plan")
}

#[test]
fn each_singing_part_sings_in_its_voice_at_its_volume() {
    let plan = plan_of(
        r#""Soprano" [S]: notes { instrument: soprano, volume: 60% }, "Alto" [A]: notes { sound: chimera tenor }, "Words" [w]: lyrics [S, A]"#,
    );
    assert_eq!(plan.sample_rate, 44_100);
    assert_eq!(
        plan.parts
            .iter()
            .map(|part| (part.voice, part.volume_percent, part.notes.len()))
            .collect::<Vec<_>>(),
        vec![(Voice::Soprano, 60, 2), (Voice::Tenor, 100, 2)]
    );
}

#[test]
fn parts_without_a_chimera_sound_sing_nothing() {
    let plan = plan_of(r#""Soprano" [S]: notes, "Alto" [A]: notes, "Words" [w]: lyrics [S, A]"#);
    assert!(plan.parts.is_empty());
}

#[test]
fn a_singing_part_with_no_words_to_sing_is_left_out() {
    let source = "parts [\"Soprano\" [S]: notes { instrument: soprano }, \"Alto\" [A]: notes { instrument: alto }, \"Words\" [w]: lyrics [S]],\nscore \"\"\"\ntime=2/4 key=C4 bpm=60\n[S] 1 2\n[A] 1 2\n[w] 我 们\n\"\"\",\n";
    let score = crate::compile(source, "test.poentaro", &[]).expect("compiles");
    let voices = singing_plan(&score, 44_100)
        .expect("plan")
        .parts
        .iter()
        .map(|part| part.voice)
        .collect::<Vec<_>>();
    assert_eq!(voices, vec![Voice::Soprano]);
}

#[test]
fn a_singing_part_keeps_its_own_dynamics() {
    let source = r#"
parts ["Soprano" [S]: notes { sound: chimera soprano }, "Alto" [A]: notes { sound: chimera alto }, "Words" [w]: lyrics [S, A]],
score """
[S] !p !< 1 2 !end !f 3 4
[A] !mf 1 2 3 4
[w] 我 们 欢 唱
""",
"#;
    let score = crate::compile(source, "dynamics.poentaro", &[]).expect("score");
    let plan = singing_plan(&score, 44_100).expect("plan");
    let gains = plan
        .parts
        .iter()
        .map(|part| part.notes.iter().map(|note| note.gain).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(gains, [vec![0.6, 0.9, 1.2, 1.2], vec![1.0; 4]]);
}
