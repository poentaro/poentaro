use super::*;

#[test]
fn quantizes_colliding_taps_and_splits_at_barlines() {
    let measures = quantize_recorded_rhythm(&[7, 12], &[2.1, 2.3, 9.2, 18.95], 2).unwrap();
    use RecordedRhythmEventKind::{Continuation, Onset, Silence};
    let event = |duration, kind| RecordedRhythmEvent { duration, kind };
    assert_eq!(
        measures,
        vec![
            vec![event(2, Silence), event(5, Onset)],
            vec![event(2, Continuation), event(10, Onset)],
        ]
    );
}

#[test]
fn preserves_a_tap_quantized_to_an_incomplete_measure_boundary() {
    let measures = quantize_recorded_rhythm(&[7, 8], &[-1.0, 6.7, 15.0], 4).unwrap();
    assert_eq!(measures[0][0].kind, RecordedRhythmEventKind::Silence);
    assert_eq!(measures[1][0].kind, RecordedRhythmEventKind::Onset);
}
