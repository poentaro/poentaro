use itertools::Itertools;

use crate::source_edit::{ByteRange, RecordedRhythmEvent, RecordedRhythmEventKind};

use super::apply::{appended_measures, measure_edit, splice, SourceEdit};
use super::document::{ScoreDocument, ScoreMeasure};
use super::editable::{editable_part, EditablePart};
use super::find_part;
use super::recorded_rhythm::{
    normalize_recorded_rhythm, recorded_chunks, RecordedRhythmTake, RhythmClock,
};

/// Timing after the last written measure, measured from the recording start.
pub struct RhythmRecordingTail {
    pub last_written_measure: usize,
    pub start_seconds: f64,
    pub measure_seconds: f64,
    pub click_offsets_seconds: Vec<f64>,
}

pub fn rhythm_recording_tail(
    source: &str,
    part: &str,
    first_measure: usize,
) -> Option<RhythmRecordingTail> {
    let document = ScoreDocument::load(source).ok()?;
    recording_tail(source, &document, part, first_measure)
}

fn recording_tail(
    source: &str,
    document: &ScoreDocument,
    part: &str,
    first_measure: usize,
) -> Option<RhythmRecordingTail> {
    let tail_measure = document.measures.len();
    let guide = String::from("0");
    let padded = splice(
        source,
        vec![appended_measures(source, document, part, &[&guide])],
    );
    let score = crate::compile(&padded, "input.poentaro", &[]).ok()?;
    let range = crate::midi::build_measure_range_score(&score, first_measure, tail_measure)?;
    let timeline = crate::midi::PlaybackTimeline::new(&range.measures).ok()?;
    let &end = timeline.measure_start_ticks.last()?;
    let start = *timeline
        .measure_start_ticks
        .get(tail_measure.checked_sub(first_measure)?)?;
    let meter = range
        .measures
        .iter()
        .rev()
        .find_map(|measure| measure.time_signature.as_ref());
    let start_seconds = timeline.seconds_at(start);
    Some(RhythmRecordingTail {
        last_written_measure: tail_measure.checked_sub(1)?,
        start_seconds,
        measure_seconds: timeline.seconds_at(end) - start_seconds,
        click_offsets_seconds: (start..end)
            .step_by(crate::midi::metronome::beat_ticks(meter))
            .map(|tick| timeline.seconds_at(tick) - start_seconds)
            .collect(),
    })
}

fn pad_for_recording(
    source: &str,
    document: &ScoreDocument,
    part: &str,
    first_measure: usize,
    onsets: &[f64],
) -> Option<String> {
    let tail = recording_tail(source, document, part, first_measure)?;
    let latest = onsets
        .iter()
        .copied()
        .filter(|onset| onset.is_finite())
        .reduce(f64::max)?;
    if tail.measure_seconds <= 0.0 {
        return None;
    }
    // Leave a bar after the latest tap for attacks quantized across a barline.
    let extra = ((latest - tail.start_seconds) / tail.measure_seconds)
        .floor()
        .max(0.0) as usize;
    let guide = String::from("0");
    let guides = vec![&guide; extra.checked_add(2)?];
    Some(splice(
        source,
        vec![appended_measures(source, document, part, &guides)],
    ))
}

/// Splices a rhythm take into the selected part, extending to the last
/// quantized attack, appending measures as needed when the selection does not limit it.
pub fn apply_recorded_rhythm(
    source: &str,
    abbreviation: &str,
    range: std::ops::RangeInclusive<usize>,
    onsets: &[f64],
    grid: u32,
    stop_at_selection_end: bool,
) -> Option<RecordedRhythmTake> {
    use crate::source_edit::quantize_recorded_rhythm;

    let (first_measure, last_measure) = (*range.start(), *range.end());
    let document = ScoreDocument::load(source).ok()?;
    let index = find_part(&document, abbreviation).ok()?;
    let declaration = document.declarations.get(index)?;
    if declaration.kind != crate::ast::parsed::PartKind::Notes
        || declaration.follow_target.is_some()
    {
        return None;
    }
    let part = editable_part(&document, index).ok()?;
    document.measures.get(range)?;
    let padded = if stop_at_selection_end {
        None
    } else {
        Some(pad_for_recording(
            source,
            &document,
            abbreviation,
            first_measure,
            onsets,
        )?)
    };
    let capture_source = padded.as_deref().unwrap_or(source);
    let capture_document = ScoreDocument::load(capture_source).ok()?;
    let capture_end = if stop_at_selection_end {
        last_measure
    } else {
        capture_document.measures.len().checked_sub(1)?
    };
    let durations = capture_document
        .measures
        .get(first_measure..=capture_end)?
        .iter()
        .map(|measure| measure.capacity)
        .collect_vec();
    let score = crate::compile(capture_source, "input.poentaro", &[]).ok()?;
    let clock = RhythmClock::new(&score, first_measure, capture_end, &durations)?;
    let mut rhythm = quantize_recorded_rhythm(&durations, &clock.score_onsets(onsets), grid)?;
    let last_measure = captured_end(&rhythm, first_measure, last_measure, stop_at_selection_end)?;
    let range = first_measure..=last_measure;
    rhythm.truncate(range.clone().count());
    normalize_recorded_rhythm(&mut rhythm, &score, first_measure);
    let chunks = recorded_chunks(capture_source, &score, abbreviation, range, &rhythm)?;
    let source = write_recorded_chunks(source, &document, &part, first_measure, &chunks, &score)?;
    let updated = ScoreDocument::load(&source).ok()?;
    let onsets = recorded_onset_ranges(&updated, index, first_measure, &rhythm, &chunks)?;
    Some(RecordedRhythmTake {
        source,
        onsets,
        last_measure,
        playback: clock.playback(&rhythm)?,
        timeline: clock.timeline,
    })
}

fn write_recorded_chunks(
    source: &str,
    document: &ScoreDocument,
    part: &EditablePart,
    first_measure: usize,
    chunks: &[Vec<String>],
    score: &crate::ast::grouped::Score,
) -> Option<String> {
    let abbreviation = &document.declarations.get(part.index)?.abbreviation;
    let written_end = (first_measure + chunks.len()).min(document.measures.len());
    let measures = document.measures.get(first_measure..written_end)?;
    let mut edits: Vec<_> = measures
        .iter()
        .zip(chunks)
        .enumerate()
        .filter_map(|(offset, (measure, events))| {
            measure_edit(
                source,
                measure,
                part,
                abbreviation,
                measure
                    .written_line(part.index)
                    .and_then(|_| part.chunks.get(first_measure + offset)),
                Some(&events.join(" ")),
            )
        })
        .chain(rhythm_boundary_edits(
            source,
            score,
            abbreviation,
            first_measure,
            measures,
        )?)
        .unique_by(|edit| (edit.span.start, edit.span.end))
        .collect();
    if chunks.len() > measures.len() {
        let extra = chunks
            .iter()
            .skip(measures.len())
            .map(|events| events.join(" "))
            .collect_vec();
        edits.push(appended_measures(
            source,
            document,
            abbreviation,
            &extra.iter().collect_vec(),
        ));
    }
    Some(splice(source, edits))
}

fn captured_end(
    rhythm: &[Vec<RecordedRhythmEvent>],
    first_measure: usize,
    selected_end: usize,
    stop_at_selection_end: bool,
) -> Option<usize> {
    if stop_at_selection_end {
        return Some(selected_end);
    }
    let last_attack = rhythm.iter().rposition(|measure| {
        measure
            .iter()
            .any(|event| event.kind == RecordedRhythmEventKind::Onset)
    })?;
    Some(selected_end.max(first_measure + last_attack))
}

/// Remove the markers outside the rewritten measures that would otherwise
/// remain attached to notes in the old rhythm.
fn rhythm_boundary_edits(
    source: &str,
    score: &crate::ast::grouped::Score,
    part: &str,
    first_measure: usize,
    measures: &[ScoreMeasure],
) -> Option<Vec<SourceEdit>> {
    use crate::ast::grouped::NoteEvent;
    use crate::ast::parsed::ParsedTrack;

    let start = measures.first()?.start;
    let end = measures.last()?.end;
    let parsed = crate::parser::parse(source, "input.poentaro", &[]).ok()?;
    let slur_markers = parsed
        .tracks
        .into_iter()
        .map(|ParsedTrack::Timed(track)| track)
        .filter(|track| track.abbreviation == part)
        .flat_map(|track| track.slur_groups)
        .filter(move |group| {
            group.open_paren_span.start < end && group.close_paren_span.end > start
        })
        .flat_map(|group| [group.open_paren_span, group.close_paren_span])
        .filter(move |span| span.end <= start || span.start >= end);
    let incoming_tie = first_measure
        .checked_sub(1)
        .and_then(|index| score.measures.get(index))
        .and_then(|measure| {
            measure
                .parts
                .iter()
                .find(|row| row.name().is_some_and(|name| name == part))
        })
        .and_then(|row| row.slice().notes.events.last())
        .and_then(|event| match event {
            NoteEvent::Note(note) => note.tie_to_next_span,
            _ => None,
        })
        .filter(|span| span.end <= start);
    Some(
        slur_markers
            .chain(incoming_tie)
            .map(|span| SourceEdit::new(span.start, span.end, ""))
            .collect(),
    )
}

fn recorded_onset_ranges(
    document: &ScoreDocument,
    part: usize,
    first_measure: usize,
    rhythm: &[Vec<RecordedRhythmEvent>],
    chunks: &[Vec<String>],
) -> Option<Vec<Vec<ByteRange>>> {
    let mut onsets: Vec<Vec<ByteRange>> = Vec::new();
    for (offset, (events, tokens)) in rhythm.iter().zip(chunks).enumerate() {
        let line = document
            .measures
            .get(first_measure + offset)?
            .written_line(part)?;
        let mut start = line.content_start;
        for (event, token) in events.iter().zip(tokens) {
            let end = start + token.len();
            let range = ByteRange {
                start_byte: u32::try_from(start).ok()?,
                end_byte: u32::try_from(end).ok()?,
            };
            match event.kind {
                RecordedRhythmEventKind::Silence => {}
                RecordedRhythmEventKind::Onset => onsets.push(vec![range]),
                RecordedRhythmEventKind::Continuation => onsets.last_mut()?.push(range),
            }
            start = end + 1;
        }
    }
    Some(onsets)
}
