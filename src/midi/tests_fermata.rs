use midly::{MetaMessage, MidiMessage, Smf, TrackEventKind};

use crate::{collect_measure_diagnostics, compile, render_svgs};

use super::{measure_start_times_seconds, note_timings_seconds, write_midi};

const DEMO: &str = include_str!("../../demo/17-fermata-holds.poentaro");

#[test]
fn fermata_holds_sync_midi_and_playback_across_voices() {
    let score = compile(DEMO, "holds.poentaro", &[]).unwrap();
    assert!(collect_measure_diagnostics(&score).is_empty());
    let written = compile(
        &DEMO.replace("^+2", "^").replace("^+1", "^"),
        "holds.poentaro",
        &[],
    )
    .unwrap();
    assert_eq!(render_svgs(&score).unwrap(), render_svgs(&written).unwrap());
    assert_eq!(
        measure_start_times_seconds(&score).unwrap(),
        [0.0, 3.0, 5.5]
    );

    let timings = note_timings_seconds(&score, None, None).unwrap();
    let melody: Vec<_> = timings
        .iter()
        .filter(|note| note.source_part_index == 0)
        .map(|note| (note.start_s, note.end_s))
        .collect();
    assert_eq!(
        melody,
        [
            (0.0, 0.5),
            (0.5, 2.0),
            (2.0, 2.5),
            (2.5, 3.0),
            (3.0, 3.5),
            (3.5, 4.5),
            (4.5, 5.0),
            (5.0, 5.5)
        ]
    );
    assert_eq!(
        timings
            .iter()
            .find(|note| note.source_part_index == 1)
            .unwrap()
            .end_s,
        3.0
    );

    let midi = write_midi(&score).unwrap();
    let smf = Smf::parse(&midi).unwrap();
    let mut tick = 0;
    let attacks: Vec<_> = smf
        .tracks
        .first()
        .unwrap()
        .iter()
        .filter_map(|event| {
            tick += event.delta.as_int();
            match event.kind {
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOn { .. },
                } => Some((channel.as_int(), tick)),
                _ => None,
            }
        })
        .collect();
    assert_eq!(
        attacks,
        [
            (0, 0),
            (1, 0),
            (0, 480),
            (0, 1920),
            (0, 2400),
            (0, 2880),
            (1, 2880),
            (0, 4320),
            (1, 4320),
            (0, 4800),
            (1, 4800)
        ]
    );
}

#[test]
fn final_held_rest_extends_midi_end_of_track() {
    let source = DEMO
        .replace("5 0^+1 4 3", "5 4 3 0^+12")
        .replace("5, 0^+1 4, 1,", "5, 4, 1, 0");
    let score = compile(&source, "holds.poentaro", &[]).unwrap();
    assert!(collect_measure_diagnostics(&score).is_empty());
    let midi = write_midi(&score).unwrap();
    let smf = Smf::parse(&midi).unwrap();
    let track = smf.tracks.first().unwrap();
    assert!(matches!(
        track.last().unwrap().kind,
        TrackEventKind::Meta(MetaMessage::EndOfTrack)
    ));
    assert_eq!(
        track.iter().map(|event| event.delta.as_int()).sum::<u32>(),
        22 * 480
    );
}

#[test]
fn invalid_hold_duration_is_diagnosed() {
    for suffix in ["^+", "^+256", "^+-1"] {
        let score = compile(&DEMO.replace("^+2", suffix), "holds.poentaro", &[]).unwrap();
        assert!(!collect_measure_diagnostics(&score).is_empty(), "{suffix}");
    }
}
