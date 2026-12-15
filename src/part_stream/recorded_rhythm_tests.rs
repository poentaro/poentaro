fn apply_selected_rhythm(
    source: &str,
    part: &str,
    range: std::ops::RangeInclusive<usize>,
    onsets: &[f64],
    grid: u32,
) -> Option<super::recorded_rhythm::RecordedRhythmTake> {
    super::apply_recorded_rhythm(source, part, range, onsets, grid, true)
}

const MELODY_AND_BASS: &str = r#"parts ["Melody" [M]: notes, "Bass" [B]: notes],

score """
    [M]   1  2 3 4   // intro
    [B] 1 1 1 1

    [M] 5 6 7 1 // second
    [B] 1 1 1 1
    """,
"#;

#[test]
fn recorded_rhythm_uses_playback_seconds_and_rewrites_only_the_target_measure() {
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=0, &[0.25, 0.625], 1).unwrap();
    assert_eq!(
        take.source,
        MELODY_AND_BASS.replace("1  2 3 4", "0_ 1_. 2_. - -")
    );
    let start = take.onsets[0][0].start_byte as usize;
    let end = take.onsets[0][0].end_byte as usize;
    assert_eq!(&take.source[start..end], "1_.");
}

#[test]
fn a_recorded_onset_crossing_a_barline_reenters_as_one_tied_pitch() {
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=1, &[1.5, 2.5], 2).unwrap();
    assert_eq!(take.onsets.len(), 2);
    assert_eq!(take.onsets[0].len(), 2);
    let pitched = crate::source_edit::reenter_pitch(
        &take.source,
        "M",
        &take.onsets[0],
        &crate::source_edit::ReentryPitch {
            degree: crate::ast::parsed::NumberedPitch::Three,
            accidental: crate::ast::parsed::Accidental::Natural,
            octave: 0,
        },
        true,
    );
    assert!(pitched.source.contains("[M]   0 - - 3~"));
    assert!(pitched.source.contains("[M] 3 2 - -"));
    crate::compile(&pitched.source, "take.poentaro", &[]).unwrap();
}

#[test]
fn pitch_entry_finds_recorded_rests_hidden_by_engraving() {
    let rests = MELODY_AND_BASS.replace("1  2 3 4", "0 - - -");
    let take = apply_selected_rhythm(&rests, "M", 0..=0, &[0.25], 2).unwrap();
    let onset = take.onsets[0][0].start_byte as usize;
    let visible =
        crate::note_spans::list_note_spans_from_source(&take.source, "take.poentaro", None)
            .unwrap();
    assert!(!visible.spans.iter().any(|span| span.start == Some(onset)));
    let pitchable =
        crate::note_spans::list_pitch_input_spans(&take.source, "take.poentaro").unwrap();
    assert!(pitchable.spans.iter().any(|span| span.start == Some(onset)));
}

#[test]
fn recorded_rhythm_preview_and_playback_follow_the_quantized_grid() {
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=0, &[0.24, 0.76], 2).unwrap();
    assert_eq!(take.playback.onsets_seconds, vec![0.25, 0.75]);
    assert_eq!(take.playback.duration_seconds, 2.0);
    assert!(!take.preview("M", 0, 0).unwrap().is_empty());
}

#[test]
fn extra_taps_become_rests_after_the_written_pitches_are_used() {
    let source = MELODY_AND_BASS.replace("1  2 3 4", "6b,~ 6b, 0 1'");
    let take = apply_selected_rhythm(&source, "M", 0..=0, &[0.0, 0.5, 1.0, 1.5], 2).unwrap();
    assert!(take.source.contains("[M]   6b, 1' 0 0   // intro"));
    assert_eq!(take.onsets.len(), 4);
    assert!(!take.preview("M", 0, 0).unwrap().is_empty());
}

#[test]
fn a_cross_bar_take_on_rests_keeps_its_tie_in_the_applied_score() {
    let source = MELODY_AND_BASS
        .replace("1  2 3 4", "0 - - -")
        .replace("5 6 7 1", "0 - - -");
    let take = apply_selected_rhythm(&source, "M", 0..=1, &[1.5, 2.5], 2).unwrap();
    assert!(take.source.contains("[M]   0 - - 1~   // intro"));
    assert!(take.source.contains("[M] 1 0 - - // second"));
    let spans = crate::note_spans::list_pitch_input_spans(&take.source, "take.poentaro").unwrap();
    let tied_ids: Vec<_> = take
        .onsets
        .first()
        .unwrap()
        .iter()
        .map(|fragment| {
            spans
                .spans
                .iter()
                .find(|span| {
                    span.part_abbreviation.as_deref() == Some("M")
                        && span.start == Some(fragment.start_byte as usize)
                })
                .unwrap()
                .note_id
        })
        .collect();
    assert!(matches!(tied_ids.as_slice(), [from, to] if from == to));
}

#[test]
fn rhythm_and_pitch_previews_keep_written_measure_numbers() {
    use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant};

    fn has_number(elements: &[SvgElement], number: &str) -> bool {
        elements.iter().any(|element| match &element.kind {
            SvgKind::Group { children, .. } => has_number(children, number),
            SvgKind::TextWithTspans { spans, .. }
                if element.variant == Some(SvgVariant::DirectiveLine) =>
            {
                matches!(spans.as_slice(), [span] if span.content == number)
            }
            _ => false,
        })
    }

    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 1..=1, &[0.25], 2).unwrap();
    let rhythm = take.preview("M", 1, 1).unwrap();
    let pitch = crate::render_pitch_input(&take.source, "M", 1, 1)
        .unwrap()
        .documents;
    for documents in [rhythm, pitch] {
        assert!(documents.iter().any(|doc| has_number(&doc.elements, "2")));
        assert!(!documents.iter().any(|doc| has_number(&doc.elements, "1")));
    }
}

#[test]
fn a_take_keeps_each_attacks_accent_and_fermata() {
    let source = MELODY_AND_BASS.replace("1  2 3 4", "1> 2^ 3 4");
    let take = apply_selected_rhythm(&source, "M", 0..=0, &[0.0, 0.5, 1.0, 1.5], 2).unwrap();
    assert!(
        take.source.contains("[M]   1> 2^ 3 4   // intro"),
        "{}",
        take.source
    );
}

#[test]
fn replacing_rhythm_removes_slurs_inside_the_take() {
    let source = MELODY_AND_BASS.replace("1  2 3 4", "(1 2) 3 4");
    let take = apply_selected_rhythm(&source, "M", 0..=0, &[0.0, 0.5, 1.0, 1.5], 2).unwrap();
    assert_eq!(take.source, MELODY_AND_BASS.replace("1  2 3 4", "1 2 3 4"));
}

#[test]
fn replacing_rhythm_clears_the_other_end_of_a_slur() {
    let source = MELODY_AND_BASS
        .replace("1  2 3 4", "1 2 3 (4")
        .replace("5 6 7 1", "5) 6 7 1");
    for measure in 0..=1 {
        let take = apply_selected_rhythm(&source, "M", measure..=measure, &[0.0, 0.5, 1.0, 1.5], 2)
            .unwrap();
        assert_eq!(take.source, MELODY_AND_BASS.replace("1  2 3 4", "1 2 3 4"));
    }
}

#[test]
fn replacing_rhythm_clears_a_tie_at_either_edge() {
    let source = MELODY_AND_BASS
        .replace("1  2 3 4", "1 2 3 4~")
        .replace("5 6 7 1", "4 6 7 1");
    for measure in 0..=1 {
        let take = apply_selected_rhythm(&source, "M", measure..=measure, &[0.0, 0.5, 1.0, 1.5], 2)
            .unwrap();
        assert_eq!(take.source, source.replace('~', ""));
    }
}

#[test]
fn a_take_works_in_a_score_whose_lyrics_have_an_alternative_line() {
    let source = r#"parts ["Chords" [c]: chords, "Lyrics" [l]: lyrics [c], "Sing" [s]: notes],

score """
[c] 1 - - -
[l] la la

[c] 4 - - -
[l] la la
[l] lo lo
""",
"#;
    assert!(super::extract_part_stream(source, "s").is_ok());
    let take = apply_selected_rhythm(source, "s", 0..=1, &[0.0, 0.5], 2).unwrap();
    assert_eq!(take.onsets.len(), 2);
    assert!(!take.preview("s", 0, 1).unwrap().is_empty());
}

#[test]
fn consecutive_dotted_eighths_keep_their_timing_without_diagnostics() {
    let onsets = [0.0, 0.375, 0.75, 1.125, 1.5];
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=0, &onsets, 1).unwrap();
    assert!(take.source.contains("[M]   1_. 2=~ 2_ 3_~ 3= 4_. 0"));
    assert_eq!(take.playback.onsets_seconds, onsets);
    assert_eq!(take.playback.duration_seconds, 2.0);
    assert_eq!(take.onsets[1].len(), 2);
    let score = crate::compile(&take.source, "take.poentaro", &[]).unwrap();
    assert!(crate::collect_measure_diagnostics(&score).is_empty());
    assert!(!take.preview("M", 0, 0).unwrap().is_empty());
}

#[test]
fn normalized_rest_fragments_stay_silent_and_accept_one_pitch() {
    let source = MELODY_AND_BASS.replace("1  2 3 4", "0 - - -");
    let take = apply_selected_rhythm(&source, "M", 0..=0, &[0.0, 0.375, 0.625], 1).unwrap();
    assert!(take.source.contains("[M]   0_. 0= 0= 0_. - -"));
    let pitched = crate::source_edit::reenter_pitch(
        &take.source,
        "M",
        &take.onsets[1],
        &crate::source_edit::ReentryPitch {
            degree: crate::ast::parsed::NumberedPitch::Three,
            accidental: crate::ast::parsed::Accidental::Natural,
            octave: 0,
        },
        true,
    );
    assert!(pitched.source.contains("[M]   0_. 3=~ 3= 0_. - -"));
    assert!(!take.preview("M", 0, 0).unwrap().is_empty());
}

#[test]
fn a_dotted_eighth_with_a_sixteenth_tail_keeps_its_spelling() {
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=0, &[0.0, 0.375, 0.5], 1).unwrap();
    assert!(take.source.contains("[M]   1_. 2= 3 - -"));
    assert_eq!(take.onsets[0].len(), 1);
}

#[test]
fn recording_can_extend_past_the_selection_through_the_last_attack() {
    let source = MELODY_AND_BASS.replace(
        "    \"\"\",",
        "\n    [M] 3 3 3 3\n    [B] 1 1 1 1\n    \"\"\",",
    );
    let taps = [0.25, 2.5];
    let bounded = apply_selected_rhythm(&source, "M", 0..=0, &taps, 1).unwrap();
    let extended = super::apply_recorded_rhythm(&source, "M", 0..=0, &taps, 1, false).unwrap();

    assert_eq!(bounded.last_measure, 0);
    assert_eq!(bounded.onsets.len(), 1);
    assert_eq!(extended.last_measure, 1);
    assert_eq!(extended.onsets.len(), 2);
    assert!(extended.source.contains("[M] 3 3 3 3"));
}

#[test]
fn recording_appends_measures_through_the_last_tap() {
    let take =
        super::apply_recorded_rhythm(MELODY_AND_BASS, "M", 1..=1, &[0.25, 2.5, 4.5], 1, false)
            .unwrap();

    assert_eq!(take.last_measure, 3);
    assert_eq!(take.onsets.len(), 3);
    assert_eq!(take.playback.onsets_seconds, [0.25, 2.5, 4.5]);
    assert_eq!(take.playback.duration_seconds, 6.0);
    assert!(take.source.contains("[M]   1  2 3 4   // intro"));
    let score = crate::compile(&take.source, "input.poentaro", &[]).unwrap();
    assert_eq!(score.measures.len(), 4);
    assert!(take.preview("M", 1, 3).is_some());
}

#[test]
fn tail_clicks_follow_the_final_written_meter_and_tempo() {
    let source = MELODY_AND_BASS.replace(
        "[M] 5 6 7 1 // second\n    [B] 1 1 1 1",
        "time=6/8 bpm=60\n    [M] 5 6 7\n    [B] 1 1 1",
    );
    let tail = super::rhythm_recording_tail(&source, "M", 1).unwrap();

    assert_eq!(tail.last_written_measure, 1);
    assert_eq!(tail.start_seconds, 3.0);
    assert_eq!(tail.measure_seconds, 3.0);
    assert_eq!(tail.click_offsets_seconds, [0.0, 1.5]);
}

#[test]
fn a_recorded_quarter_starting_a_sixteenth_before_midbar_is_tied() {
    let onsets = [0.0, 0.5, 0.75, 0.875, 1.375];
    let take = apply_selected_rhythm(MELODY_AND_BASS, "M", 0..=0, &onsets, 1).unwrap();

    assert!(take.source.contains("4=~ 4_."));
    assert_eq!(take.playback.onsets_seconds, onsets);
    assert_eq!(take.onsets[3].len(), 2);
    let score = crate::compile(&take.source, "take.poentaro", &[]).unwrap();
    assert!(crate::collect_measure_diagnostics(&score).is_empty());
}
