use super::*;
use crate::note_spans::list_pitch_input_spans;

const SOURCE: &str = r#"parts ["Melody" [M]: notes, "Bass" [B]: notes],

score """
    [M] 1 2~ 2 3
    [B] 5 - 5 -

    [M] 4 5 6 7
    [B] 5 - - -
    """,
"#;

fn span_at(source: &str, part: &str, token: &str) -> NoteSourceSpan {
    let offset = source.find(token).unwrap_or_default();
    list_pitch_input_spans(source, "input.poentaro")
        .map(|result| result.spans)
        .unwrap_or_default()
        .into_iter()
        .find(|span| span.part_abbreviation.as_deref() == Some(part) && span.start == Some(offset))
        .unwrap()
}

fn texts<'a>(source: &'a str, step: &PitchStep) -> Vec<&'a str> {
    step.ranges
        .iter()
        .map(|range| &source[range.start_byte as usize..range.end_byte as usize])
        .collect()
}

#[test]
fn a_tied_run_is_one_step_and_the_cursor_starts_at_the_selected_note() {
    let start = span_at(SOURCE, "M", "2~");
    let steps = pitch_input_steps(SOURCE, "M", &start, None, 0, 0);
    let all = steps
        .steps
        .iter()
        .map(|step| texts(SOURCE, step))
        .collect_vec();
    assert_eq!(all, vec![vec!["1"], vec!["2~", "2"], vec!["3"]]);
    assert_eq!(steps.cursor, Some(1));
}

#[test]
fn a_start_in_another_part_is_placed_by_time() {
    let start = list_pitch_input_spans(SOURCE, "input.poentaro")
        .unwrap()
        .spans
        .into_iter()
        .filter(|span| span.part_abbreviation.as_deref() == Some("B"))
        .nth(1)
        .unwrap();
    let steps = pitch_input_steps(SOURCE, "M", &start, None, 0, 1);
    assert_eq!(steps.cursor, Some(2));
    assert_eq!(steps.steps.len(), 7);
    assert_eq!(steps.steps[3].measure_index, 1);
}

#[test]
fn a_recorded_onset_across_a_barline_is_one_step_that_ties_its_fragments() {
    let source = SOURCE
        .replace("1 2~ 2 3", "0 0 0 0")
        .replace("4 5 6 7", "0 0 0 0");
    let first = source.find("[M] 0").unwrap() + 4 + 6;
    let second = source.rfind("[M] 0").unwrap() + 4;
    let onsets = vec![vec![
        ByteRange {
            start_byte: first as u32,
            end_byte: first as u32 + 1,
        },
        ByteRange {
            start_byte: second as u32,
            end_byte: second as u32 + 1,
        },
    ]];
    let recorded = RecordedOnsets {
        part: "M",
        onsets: &onsets,
    };
    let start = span_at(&source, "M", "0 0 0 0");
    let steps = pitch_input_steps(&source, "M", &start, Some(&recorded), 0, 1);
    let tied = steps
        .steps
        .iter()
        .find(|step| step.ranges.len() == 2)
        .unwrap();
    assert!(tied.tie_fragments);
    assert_eq!(steps.steps.len(), 7);
}

#[test]
fn remapping_shifts_later_ranges_by_the_rewritten_steps_growth() {
    let range = |start_byte, end_byte| ByteRange {
        start_byte,
        end_byte,
    };
    let step = |ranges: Vec<ByteRange>| PitchStep {
        measure_index: 0,
        ranges,
        tie_fragments: false,
    };
    let steps = vec![step(vec![range(0, 1)]), step(vec![range(2, 3)])];
    let remapped = remap_pitch_steps(steps, 0, &[range(0, 2)]);
    assert_eq!(remapped[0].ranges, vec![range(0, 2)]);
    assert_eq!(remapped[1].ranges, vec![range(3, 4)]);
}

#[test]
fn shifting_the_keyboard_moves_every_key_by_scale_steps() {
    let key = |keyboard: &PitchKeyboard, key: char| {
        keyboard
            .keys
            .iter()
            .find(|binding| binding.key == key)
            .map(|binding| (binding.degree.clone(), binding.octave))
    };
    let home = pitch_keyboard(0);
    assert_eq!(key(&home, 'd'), Some((NumberedPitch::One, 0)));
    assert_eq!(key(&home, 'a'), Some((NumberedPitch::Six, -1)));
    assert_eq!(key(&pitch_keyboard(1), 'l'), Some((NumberedPitch::One, 1)));
    assert_eq!(
        key(&pitch_keyboard(-1), 'd'),
        Some((NumberedPitch::Seven, -1))
    );
    let clamped = pitch_keyboard(9);
    assert_eq!(clamped.shift, 7);
    assert!(!clamped.can_shift_up && clamped.can_shift_down);
}
