use itertools::Itertools;

use super::range_edit::{overlaps_any, ByteRange, RangeEditResult, SourceEdit};
use crate::ast::parsed::{
    ParsedDocument, ParsedMeasureSlot, ParsedTimedTrack, ParsedTrack, PartMark, ScoreEvent,
};
use crate::error::{Span, Spanned};
use crate::parser::{
    self,
    score::{
        directive_keyword::{
            classify_directive_token, tokenize_directive_tokens, DirectiveKey, DirectiveToken,
        },
        measure_group,
    },
};

#[derive(Clone, Copy)]
pub enum NotationMark {
    Fermata,
    Accent,
    Breath,
    Ritardando,
    Accelerando,
    Crescendo,
    Diminuendo,
}

/// Adds marks to written notes, or starts a tempo change at the first selected
/// measure. Existing marks and tempo instructions are preserved.
pub fn add_notation_mark(
    source: &str,
    ranges: &[ByteRange],
    mark: NotationMark,
) -> RangeEditResult {
    let Ok(parsed) = parser::parse(source, "input.poentaro", &[]) else {
        return RangeEditResult::unchanged(source);
    };
    if matches!(mark, NotationMark::Ritardando | NotationMark::Accelerando) {
        return tempo_edit(source, ranges, parsed, mark)
            .unwrap_or_else(|| RangeEditResult::unchanged(source));
    }

    if matches!(mark, NotationMark::Crescendo | NotationMark::Diminuendo) {
        let mut endpoints = std::collections::HashSet::new();
        let edits = parsed
            .tracks
            .iter()
            .filter_map(|ParsedTrack::Timed(track)| hairpin_edits(source, track, ranges, mark))
            .filter(|[start, end]| {
                // Follow parts can share the same written notes.
                if endpoints.contains(&start.span.start) || endpoints.contains(&end.span.start) {
                    return false;
                }
                endpoints.extend([start.span.start, end.span.start]);
                true
            })
            .flatten()
            .collect_vec();
        return RangeEditResult::from_edits(source, ranges, edits);
    }

    let edits = parsed
        .tracks
        .iter()
        .flat_map(|ParsedTrack::Timed(track)| &track.measure_slots)
        .filter_map(|slot| match slot {
            ParsedMeasureSlot::Real { events } => Some(events.as_slice()),
            ParsedMeasureSlot::EmptyNote { .. } => None,
        })
        .flat_map(|events| match mark {
            NotationMark::Breath => ranges
                .iter()
                .filter_map(|range| breath_edit(source, events, *range))
                .collect_vec(),
            _ => events
                .iter()
                .unique_by(|event| (event.span.start, event.span.end))
                .filter(|event| overlaps_any(ranges, event.span))
                .filter_map(|event| suffix_edit(source, event, mark))
                .collect_vec(),
        })
        .unique_by(|edit| edit.span.start)
        .collect_vec();
    RangeEditResult::from_edits(source, ranges, edits)
}

fn insert_at(offset: usize, replacement: impl Into<String>) -> SourceEdit {
    SourceEdit {
        span: Span::new(offset, offset),
        replacement: replacement.into(),
    }
}

fn written_rest(source: &str, event: &Spanned<ScoreEvent>) -> bool {
    matches!(&event.value, ScoreEvent::Rest(rest) if !rest.implicit_fill)
        && source
            .get(event.span.start..event.span.end)
            .is_some_and(|text| text.starts_with('0'))
}

fn suffix_edit(
    source: &str,
    event: &Spanned<ScoreEvent>,
    mark: NotationMark,
) -> Option<SourceEdit> {
    let text = source.get(event.span.start..event.span.end)?;
    // Repeat atoms have a parsed pitch but cannot take a suffix.
    if !text.starts_with(|ch: char| ch.is_ascii_digit()) {
        return None;
    }
    let suffix = match (mark, &event.value) {
        (NotationMark::Fermata, ScoreEvent::Note(note)) if note.fermata.is_none() => "^",
        (NotationMark::Fermata, ScoreEvent::Rest(rest))
            if rest.fermata.is_none() && written_rest(source, event) =>
        {
            "^"
        }
        (NotationMark::Accent, ScoreEvent::Note(note)) if !note.accent => ">",
        _ => return None,
    };
    Some(insert_at(event.span.end, suffix))
}

fn breath_edit(
    source: &str,
    events: &[Spanned<ScoreEvent>],
    range: ByteRange,
) -> Option<SourceEdit> {
    let (index, note) = events.iter().enumerate().rfind(|(_, event)| {
        range.overlaps(event.span)
            && match &event.value {
                ScoreEvent::Note(_) | ScoreEvent::Chord(_) | ScoreEvent::PercussionHit(_) => true,
                ScoreEvent::Rest(_) => written_rest(source, event),
                _ => false,
            }
    })?;
    let mut following = events.iter().skip(index + 1).peekable();
    let mut end = note.span.end;
    while let Some(event) =
        following.next_if(|event| matches!(event.value, ScoreEvent::Extension { .. }))
    {
        end = end.max(event.span.end);
    }
    if matches!(
        following.peek().map(|event| &event.value),
        Some(ScoreEvent::PartMark(PartMark::Breath))
    ) {
        return None;
    }
    let next = source.get(end..)?.chars().next();
    let text = if next.is_some_and(|ch| !ch.is_whitespace()) {
        " !breath "
    } else {
        " !breath"
    };
    Some(insert_at(end, text))
}

fn hairpin_edits(
    source: &str,
    track: &ParsedTimedTrack,
    ranges: &[ByteRange],
    mark: NotationMark,
) -> Option<[SourceEdit; 2]> {
    let mut start = None;
    let mut end = None;
    let mut open_hairpin = false;
    let mut last_selected = false;

    for event in track
        .measure_slots
        .iter()
        .filter_map(|slot| match slot {
            ParsedMeasureSlot::Real { events } => Some(events),
            ParsedMeasureSlot::EmptyNote { .. } => None,
        })
        .flatten()
    {
        match event.value {
            ScoreEvent::PartMark(PartMark::Start { .. }) => open_hairpin = true,
            ScoreEvent::PartMark(PartMark::End) => {
                open_hairpin = false;
            }
            ScoreEvent::Note(_)
            | ScoreEvent::Chord(_)
            | ScoreEvent::PercussionHit(_)
            | ScoreEvent::Rest(_) => {
                last_selected = overlaps_any(ranges, event.span)
                    && (!matches!(event.value, ScoreEvent::Rest(_)) || written_rest(source, event));
                if last_selected {
                    if open_hairpin {
                        return None;
                    }
                    start.get_or_insert(event.span.start);
                    end = Some(event.span.end);
                }
            }
            ScoreEvent::Extension { .. } if last_selected => {
                if open_hairpin {
                    return None;
                }
                end = Some(event.span.end);
            }
            _ => {}
        }
    }

    let (start, end) = (start?, end?);
    if start >= end {
        return None;
    }
    // Existing hairpins may fall between disjoint selections in this part.
    let has_interior_hairpin = track.measure_slots.iter().any(|slot| {
        let ParsedMeasureSlot::Real { events } = slot else {
            return false;
        };
        events.iter().any(|event| {
            start < event.span.start
                && event.span.start < end
                && matches!(
                    event.value,
                    ScoreEvent::PartMark(PartMark::Start { .. } | PartMark::End)
                )
        })
    });
    if has_interior_hairpin {
        return None;
    }

    let start_mark = if matches!(mark, NotationMark::Crescendo) {
        "!< "
    } else {
        "!> "
    };
    let before = source.get(..start)?.chars().next_back();
    let start_text = if before.is_some_and(|ch| !ch.is_whitespace()) {
        format!(" {start_mark}")
    } else {
        start_mark.to_owned()
    };
    let after = source.get(end..)?.chars().next();
    let end_text = if after.is_some_and(|ch| !ch.is_whitespace()) {
        " !end "
    } else {
        " !end"
    };
    Some([insert_at(start, start_text), insert_at(end, end_text)])
}

fn tempo_edit(
    source: &str,
    ranges: &[ByteRange],
    parsed: ParsedDocument,
    mark: NotationMark,
) -> Option<RangeEditResult> {
    let score_text = parser::read_document(source, &[]).score;
    let groups = measure_group::collect_groups(&score_text.text);
    let score = crate::grouper::group(parsed).ok()?;
    let (index, measure) = score
        .measures
        .iter()
        .enumerate()
        .find(|(_, measure)| overlaps_any(ranges, measure.source_span))?;
    let group = groups.get(index)?;
    let (line, offset) = group.first()?;
    let has_directives = measure_group::directive_line_count(group) == 1;
    if has_directives
        && tokenize_directive_tokens(line)
            .ok()?
            .iter()
            .any(|(token, _)| {
                matches!(
                    classify_directive_token(token),
                    Some(DirectiveToken::Assignment {
                        key: DirectiveKey::Tempo,
                        ..
                    })
                )
            })
    {
        return None;
    }
    let fixed_bpm = score
        .measures
        .iter()
        .take(index + 1)
        .rev()
        .find_map(|measure| measure.bpm)?;
    let bpm = measure
        .playback_tempo
        .map_or(f64::from(fixed_bpm), |tempo| tempo.bpm_at(0.0));
    let (direction, ratio) = match mark {
        NotationMark::Ritardando => ("rit", 0.8),
        NotationMark::Accelerando => ("accel", 1.2),
        _ => return None,
    };
    let target = (bpm * ratio).round().clamp(4.0, 60_000_000.0);
    if (direction == "rit" && target >= bpm) || (direction == "accel" && target <= bpm) {
        return None;
    }
    let offset = score_text.offset + offset;
    let directive = format!("tempo={direction}:{target}/4");
    let insertion = if has_directives {
        format!("{directive} ")
    } else {
        let indentation = source.get(..offset)?.rsplit('\n').next()?;
        format!("{directive}\n{indentation}")
    };
    Some(RangeEditResult::from_edits(
        source,
        ranges,
        vec![insert_at(offset, insertion)],
    ))
}

#[cfg(test)]
#[path = "notation_mark_tests.rs"]
mod tests;
