//! Edited stream → source: rewrite only the measures whose chunk changed.

use itertools::Itertools;

use crate::error::Span;

use super::diagnostics::has_error;
use super::document::{ScoreDocument, ScoreLine, ScoreMeasure};
use super::editable::{editable_part, EditablePart};
#[cfg(feature = "midi")]
use super::recorded_rhythm::{
    normalize_recorded_rhythm, recorded_chunks, RecordedRhythmTake, RhythmClock,
};
use super::{
    find_part, PartStreamApplyResult, PartStreamError, StreamDiagnostic, StreamDiagnosticSeverity,
    FOLLOW_PLACEHOLDER,
};

/// Replace `span` of the source with `replacement`.
pub(super) struct SourceEdit {
    span: Span,
    replacement: String,
}

impl SourceEdit {
    pub(super) fn new(start: usize, end: usize, replacement: impl Into<String>) -> Self {
        Self {
            span: Span::new(start, end),
            replacement: replacement.into(),
        }
    }
}

pub(super) fn apply(source: &str, abbreviation: &str, stream: &str) -> PartStreamApplyResult {
    let loaded = ScoreDocument::load(source).and_then(|document| {
        let index = find_part(&document, abbreviation)?;
        let part = editable_part(&document, index)?;
        Ok(LoadedPart { document, part })
    });
    let LoadedPart { document, part } = match loaded {
        Ok(loaded) => loaded,
        Err(error) => return refused(&error),
    };
    let split = part.grammar.split(stream, &document);
    if has_error(&split.diagnostics) {
        return PartStreamApplyResult {
            source: None,
            diagnostics: split.diagnostics,
            measure_starts: split.measure_starts,
            changed_measure_count: 0,
        };
    }
    let key = abbreviation;
    let mut edits: Vec<SourceEdit> = document
        .measures
        .iter()
        .enumerate()
        .filter_map(|(index, measure)| {
            measure_edit(
                source,
                measure,
                &part,
                key,
                part.chunks.get(index),
                split.chunks.get(index),
            )
        })
        .collect();
    let appended: Vec<&String> = split.chunks.iter().skip(document.measures.len()).collect();
    let changed_measure_count = edits.len() + appended.len();
    if !appended.is_empty() {
        edits.push(appended_measures(source, &document, key, &appended));
    }
    PartStreamApplyResult {
        source: Some(splice(source, edits)),
        diagnostics: split.diagnostics,
        measure_starts: split.measure_starts,
        changed_measure_count,
    }
}

/// Splices a rhythm take into the selected part's existing measure range.
#[cfg(feature = "midi")]
pub fn apply_recorded_rhythm(
    source: &str,
    abbreviation: &str,
    range: std::ops::RangeInclusive<usize>,
    onsets: &[f64],
    grid: u32,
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
    let measures = document.measures.get(range.clone())?;
    let durations = measures
        .iter()
        .map(|measure| measure.capacity)
        .collect_vec();
    let score = crate::compile(source, "input.poentaro", &[]).ok()?;
    let clock = RhythmClock::new(&score, first_measure, last_measure, &durations)?;
    let mut rhythm = quantize_recorded_rhythm(&durations, &clock.score_onsets(onsets), grid)?;
    normalize_recorded_rhythm(&mut rhythm, &score, first_measure);
    let chunks = recorded_chunks(source, &score, abbreviation, range, &rhythm)?;
    let edits = measures
        .iter()
        .zip(&chunks)
        .enumerate()
        .filter_map(|(offset, (measure, events))| {
            measure_edit(
                source,
                measure,
                &part,
                abbreviation,
                measure
                    .written_line(index)
                    .and_then(|_| part.chunks.get(first_measure + offset)),
                Some(&events.join(" ")),
            )
        })
        .chain(rhythm_boundary_edits(
            source,
            &score,
            abbreviation,
            first_measure,
            measures,
        )?)
        .unique_by(|edit| (edit.span.start, edit.span.end))
        .collect();
    let source = splice(source, edits);
    let updated = ScoreDocument::load(&source).ok()?;
    let onsets = recorded_onset_ranges(&updated, index, first_measure, &rhythm, &chunks)?;
    Some(RecordedRhythmTake {
        source,
        onsets,
        playback: clock.playback(&rhythm)?,
        timeline: clock.timeline,
    })
}

/// Remove the markers outside the rewritten measures that would otherwise
/// remain attached to notes in the old rhythm.
#[cfg(feature = "midi")]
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

#[cfg(feature = "midi")]
fn recorded_onset_ranges(
    document: &ScoreDocument,
    part: usize,
    first_measure: usize,
    rhythm: &[Vec<crate::source_edit::RecordedRhythmEvent>],
    chunks: &[Vec<String>],
) -> Option<Vec<Vec<crate::source_edit::ByteRange>>> {
    use crate::source_edit::{ByteRange, RecordedRhythmEventKind};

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

/// New measures past the last one, indented like the score's lines. A score
/// with no measures may be an empty raw string, whose closing quotes keep their
/// own line, or `""`, which becomes a raw string since measures span lines.
fn appended_measures(
    source: &str,
    document: &ScoreDocument,
    key: &str,
    chunks: &[&String],
) -> SourceEdit {
    let offset = document.append_offset;
    let lines = |indent: &str| {
        chunks
            .iter()
            .map(|chunk| format!("{indent}[{key}] {chunk}"))
            .join("\n\n")
    };
    if let Some(measure) = document.measures.first() {
        let text = lines(line_indent(source, measure.start));
        return SourceEdit::new(offset, offset, format!("\n\n{text}"));
    }
    let before = source.get(..offset).unwrap_or_default();
    let after = source.get(offset..).unwrap_or_default();
    if before.ends_with('"') && after.starts_with('"') {
        let indent = "    ";
        let text = format!("\"\"\"\n{}\n{indent}\"\"\"", lines(indent));
        return SourceEdit::new(offset - 1, offset + 1, text);
    }
    let start = line_start(source, offset);
    let line = source.get(start..).unwrap_or_default();
    if line.trim_start_matches([' ', '\t']).starts_with('"') {
        let text = lines(line_indent(source, start));
        return SourceEdit::new(start, start, format!("{text}\n"));
    }
    SourceEdit::new(offset, offset, lines(""))
}

fn line_start(source: &str, offset: usize) -> usize {
    source
        .get(..offset)
        .and_then(|before| before.rfind('\n'))
        .map_or(0, |newline| newline + 1)
}

/// The whitespace that starts the line `offset` sits on.
fn line_indent(source: &str, offset: usize) -> &str {
    let line = source.get(line_start(source, offset)..).unwrap_or_default();
    line.get(..line.len() - line.trim_start_matches([' ', '\t']).len())
        .unwrap_or_default()
}

struct LoadedPart {
    document: ScoreDocument,
    part: EditablePart,
}

pub(super) fn refused(error: &PartStreamError) -> PartStreamApplyResult {
    PartStreamApplyResult {
        source: None,
        diagnostics: vec![StreamDiagnostic {
            span: Span::new(0, 0),
            message: error.describe(),
            severity: StreamDiagnosticSeverity::Error,
        }],
        measure_starts: Vec::new(),
        changed_measure_count: 0,
    }
}

/// What a measure's new chunk asks of its source line.
enum MeasureTarget<'a> {
    /// Write exactly this content.
    Write(&'a str),
    /// Have no line: past the stream's end, or a follow part's `@`.
    Unwritten,
}

/// The edit that turns `original` into `edited` in one measure, if any.
fn measure_edit(
    source: &str,
    measure: &ScoreMeasure,
    part: &EditablePart,
    key: &str,
    original: Option<&String>,
    edited: Option<&String>,
) -> Option<SourceEdit> {
    if edited.is_some() && edited == original {
        return None;
    }
    let empty_measure = part.grammar.empty_measure(measure.capacity);
    let target = match edited {
        Some(chunk) if chunk == FOLLOW_PLACEHOLDER => MeasureTarget::Unwritten,
        Some(chunk) => MeasureTarget::Write(chunk),
        // An unwritten follow measure copies its target, so a follow part
        // that stops early writes explicit rests instead.
        None if part.grammar.is_follow() => MeasureTarget::Write(&empty_measure),
        None => MeasureTarget::Unwritten,
    };
    let written = measure.written_line(part.index);
    match (target, written) {
        (MeasureTarget::Write(content), Some(line)) => (line.content != content)
            .then(|| SourceEdit::new(line.content_start, line.content_end(), content)),
        (MeasureTarget::Write(content), None) => Some(insert_line(
            source,
            measure,
            part.index,
            &format!("[{key}] {content}"),
        )),
        (MeasureTarget::Unwritten, None) => None,
        // Removing a group's only data line would leave it empty.
        (MeasureTarget::Unwritten, Some(line)) if measure.data_lines.len() == 1 => {
            (line.content != empty_measure).then(|| {
                SourceEdit::new(
                    line.content_start,
                    line.content_end(),
                    empty_measure.clone(),
                )
            })
        }
        (MeasureTarget::Unwritten, Some(line)) => Some(remove_line(measure, line)),
    }
}

/// Removing a line takes its own `\n`, or — for the group's last line — the
/// `\n` before it, so the blank line separating the next group stays intact.
fn remove_line(measure: &ScoreMeasure, line: &ScoreLine) -> SourceEdit {
    if line.line_end < measure.end {
        SourceEdit::new(line.line_start, line.line_end + 1, "")
    } else {
        SourceEdit::new(line.line_start.saturating_sub(1), line.line_end, "")
    }
}

/// A new `[Key] chunk` line, placed before the first line of a part declared
/// after this one, or after the group's last line.
fn insert_line(source: &str, measure: &ScoreMeasure, part_index: usize, line: &str) -> SourceEdit {
    let indent = line_indent(source, measure.start);
    match measure
        .data_lines
        .iter()
        .find(|existing| existing.part_index > part_index)
    {
        Some(later) => SourceEdit::new(
            later.line_start,
            later.line_start,
            format!("{indent}{line}\n"),
        ),
        None => SourceEdit::new(measure.end, measure.end, format!("\n{indent}{line}")),
    }
}

pub(super) fn splice(source: &str, edits: Vec<SourceEdit>) -> String {
    let mut result = String::with_capacity(source.len());
    let mut cursor = 0;
    for edit in edits.into_iter().sorted_by_key(|edit| edit.span.start) {
        result.push_str(source.get(cursor..edit.span.start).unwrap_or_default());
        result.push_str(&edit.replacement);
        cursor = cursor.max(edit.span.end);
    }
    result.push_str(source.get(cursor..).unwrap_or_default());
    result
}

#[cfg(test)]
#[path = "apply_tests.rs"]
mod tests;
