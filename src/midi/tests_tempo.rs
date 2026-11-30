use midly::{MetaMessage, Smf, TrackEventKind};

use crate::ast::grouped::Score;
use crate::midi::{build_measure_range_score, measure_start_times_seconds, write_midi};
use crate::{collect_measure_diagnostics, compile, render_svgs};

use super::TPQ;

fn demo_score() -> Score {
    compile(
        include_str!("../../demo/20-tempo.poentaro"),
        "tempo.poentaro",
        &[],
    )
    .unwrap()
}

fn midi_tempos(score: &Score) -> Vec<(u32, u32)> {
    let midi = write_midi(score).unwrap();
    let mut tick = 0;
    Smf::parse(&midi)
        .unwrap()
        .tracks
        .iter()
        .flatten()
        .filter_map(|event| {
            tick += event.delta.as_int();
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => Some((tick, tempo.as_int())),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn tempo_changes_render_and_share_the_midi_playback_timeline() {
    let score = demo_score();
    assert!(collect_measure_diagnostics(&score).is_empty());
    let svg = render_svgs(&score).unwrap().join("");
    for marking in ["rit.", "accel.", "a tempo"] {
        assert!(svg.contains(marking), "missing {marking}");
    }

    let tempos = midi_tempos(&score);
    let bar = 4 * u32::from(TPQ);
    let rit = tempos
        .iter()
        .filter(|(tick, _)| (bar..3 * bar).contains(tick))
        .map(|(_, micros)| *micros)
        .collect::<Vec<_>>();
    let accel = tempos
        .iter()
        .filter(|(tick, _)| (4 * bar..5 * bar).contains(tick))
        .map(|(_, micros)| *micros)
        .collect::<Vec<_>>();
    assert!(rit.len() > 8 && rit.windows(2).all(|pair| pair.first() < pair.last()));
    assert!(accel.len() > 4 && accel.windows(2).all(|pair| pair.first() > pair.last()));
    assert!(tempos.contains(&(3 * bar, 500_000)));
    assert!(tempos.contains(&(5 * bar, 416_666)));

    let times = measure_start_times_seconds(&score).unwrap();
    for (i, seconds) in times.iter().enumerate() {
        let midi_seconds = super::timing::ticks_to_seconds(i as u32 * bar, &tempos, TPQ);
        assert!((seconds - midi_seconds).abs() < 1e-9);
    }
}

#[test]
fn playback_range_starts_at_the_written_tempo_inside_or_after_a_ramp() {
    let score = demo_score();
    let inside = build_measure_range_score(&score, 2, 2).unwrap();
    let after = build_measure_range_score(&score, 5, 5).unwrap();
    assert_eq!(midi_tempos(&inside).first(), Some(&(0, 600_000)));
    assert_eq!(midi_tempos(&after), vec![(0, 416_666)]);
}

#[test]
fn invalid_tempo_directives_report_diagnostics() {
    let demo = include_str!("../../demo/20-tempo.poentaro");
    for invalid in [
        "tempo=a-tempo",
        "tempo=rit:80/0",
        "tempo=rit:121/8",
        "tempo=rit:0/8",
        "tempo=rit:80/8 tempo=accel:160/8",
    ] {
        let source = demo.replace("tempo=rit:80/8", invalid);
        let score = compile(&source, "tempo.poentaro", &[]).unwrap();
        assert!(
            !score.measures.get(1).unwrap().diagnostics.is_empty(),
            "{invalid}"
        );
    }
}

#[test]
fn sequence_can_begin_inside_a_ramp_and_replay_its_restore() {
    let source = include_str!("../../demo/20-tempo.poentaro")
        .replace("score ", "sequence [Inside, Return, Inside],\nscore ")
        .replace(
            "[M] 2 3 4 5\n\n    tempo=a-tempo",
            "label=\"Inside\"\n    [M] 2 3 4 5\n\n    label=\"Return\" tempo=a-tempo",
        );
    let score = compile(&source, "tempo.poentaro", &[]).unwrap();
    assert!(collect_measure_diagnostics(&score).is_empty());
    let expanded = super::navigation::expand_navigation(&score).unwrap();
    let tempos = midi_tempos(&expanded);
    let bar = 4 * u32::from(TPQ);
    assert_eq!(tempos.first(), Some(&(0, 600_000)));
    assert!(tempos.contains(&(bar, 500_000)));
    let replay_start = (expanded.measures.len() as u32 - 1) * bar;
    assert!(tempos.contains(&(replay_start, 600_000)));
}

#[test]
fn reaches_target_mid_measure_and_fixed_bpm_interrupts_a_transition() {
    let source = include_str!("../../demo/20-tempo.poentaro")
        .replace("rit:80/8", "rit:80/2")
        .replace("accel:144/4", "accel:144/8")
        .replace("[M] 1 - - -", "bpm=100\n    [M] 1 - - -");
    let score = compile(&source, "tempo.poentaro", &[]).unwrap();
    let tempos = midi_tempos(&score);
    let beat = u32::from(TPQ);
    assert!(tempos.contains(&(6 * beat, 750_000)));
    assert!(!tempos
        .iter()
        .any(|(tick, _)| (6 * beat + 1..8 * beat).contains(tick)));
    assert_eq!(tempos.last(), Some(&(20 * beat, 600_000)));
}
