use midly::{MidiMessage, Smf, TrackEventKind};

use super::{build_measure_range_score, write_midi};
use crate::ast::grouped::Score;

const DEMO: &str = include_str!("../../demo/18-dynamics.poentaro");

fn velocities(score: &Score, part_channel: u8) -> Vec<u8> {
    let bytes = write_midi(score).expect("MIDI export");
    Smf::parse(&bytes)
        .expect("valid MIDI")
        .tracks
        .iter()
        .flatten()
        .filter_map(|event| match event.kind {
            TrackEventKind::Midi {
                channel,
                message: MidiMessage::NoteOn { vel, .. },
            } if channel.as_int() == part_channel && vel.as_int() != 0 => Some(vel.as_int()),
            _ => None,
        })
        .collect()
}

#[test]
fn hairpins_cross_barlines_without_affecting_the_other_part() {
    let score = crate::compile(DEMO, "dynamics.poentaro", &[]).expect("score");
    assert_eq!(
        velocities(&score, 0),
        [48, 48, 48, 60, 72, 84, 96, 96, 76, 56, 36]
    );
    assert_eq!(velocities(&score, 1), vec![80; 11]);

    let range = build_measure_range_score(&score, 1, 1).expect("second measure");
    assert_eq!(velocities(&range, 0), [72, 84, 96, 96]);
}

#[test]
fn hairpin_without_a_marked_target_holds_its_new_level() {
    let source = r#"
parts ["Melody" [M]: notes],
score """
    [M] !p !< 1 2 !end 3 4

    [M] 1 2 !mf 3 4
    """,
"#;
    let score = crate::compile(source, "dynamics.poentaro", &[]).expect("score");
    assert_eq!(velocities(&score, 0), [48, 60, 72, 72, 72, 72, 80, 80]);
}
