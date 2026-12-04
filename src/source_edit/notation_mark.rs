use itertools::Itertools;

use super::range_edit::{overlaps_any, ByteRange, RangeEditResult, SourceEdit};
use crate::ast::parsed::{ParsedMeasureSlot, ParsedTimedTrack, ParsedTrack, PartMark, ScoreEvent};
use crate::error::{Span, Spanned};
use crate::parser;

#[path = "notation_mark_tempo.rs"]
mod tempo;
use tempo::tempo_edit;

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

/// Adds or removes a notation mark using the current selection.
pub fn toggle_notation_mark(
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
        let tracks = parsed.tracks.iter().map(|ParsedTrack::Timed(track)| track);
        let existing = tracks
            .clone()
            .flat_map(|track| {
                selected_hairpins(
                    source,
                    track,
                    ranges,
                    matches!(mark, NotationMark::Crescendo),
                )
            })
            .collect_vec();
        let pairs = if existing.is_empty() {
            tracks
                .filter_map(|track| hairpin_edits(source, track, ranges, mark))
                .collect_vec()
        } else {
            existing
        };
        let edits = pairs
            .into_iter()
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
    let edits = if edits.iter().any(|edit| edit.span.start == edit.span.end) {
        edits
            .into_iter()
            .filter(|edit| edit.span.start == edit.span.end)
            .collect()
    } else {
        edits
    };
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
    let (suffix, marked) = match (mark, &event.value) {
        (NotationMark::Fermata, ScoreEvent::Note(note)) => ('^', note.fermata.is_some()),
        (NotationMark::Fermata, ScoreEvent::Rest(rest)) if written_rest(source, event) => {
            ('^', rest.fermata.is_some())
        }
        (NotationMark::Accent, ScoreEvent::Note(note)) => ('>', note.accent),
        _ => return None,
    };
    if !marked {
        return Some(insert_at(event.span.end, suffix.to_string()));
    }
    let mut stripped = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != suffix {
            stripped.push(ch);
        } else if suffix == '^' && chars.next_if_eq(&'+').is_some() {
            while chars.next_if(char::is_ascii_digit).is_some() {}
        }
    }
    Some(SourceEdit {
        span: event.span,
        replacement: stripped,
    })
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
    if let Some(mark) = following
        .take_while(|event| matches!(event.value, ScoreEvent::PartMark(_)))
        .find(|event| matches!(event.value, ScoreEvent::PartMark(PartMark::Breath)))
    {
        return Some(remove_token(source, mark.span));
    }
    let next = source.get(end..)?.chars().next();
    let text = if next.is_some_and(|ch| !ch.is_whitespace()) {
        " !breath "
    } else {
        " !breath"
    };
    Some(insert_at(end, text))
}

fn remove_token(source: &str, span: Span) -> SourceEdit {
    let before = source
        .get(..span.start)
        .and_then(|text| text.chars().next_back());
    let after = source.get(span.end..).and_then(|text| text.chars().next());
    let span = match (before, after) {
        (Some(' ' | '\t'), Some(' ' | '\t' | '\r' | '\n') | None) => {
            Span::new(span.start - 1, span.end)
        }
        (Some('(' | '{'), Some(' ' | '\t')) => Span::new(span.start, span.end + 1),
        _ => span,
    };
    SourceEdit {
        span,
        replacement: String::new(),
    }
}

fn selected_hairpins(
    source: &str,
    track: &ParsedTimedTrack,
    ranges: &[ByteRange],
    crescendo: bool,
) -> Vec<[SourceEdit; 2]> {
    let mut open = None;
    let mut selected = false;
    track
        .measure_slots
        .iter()
        .filter_map(|slot| match slot {
            ParsedMeasureSlot::Real { events } => Some(events),
            ParsedMeasureSlot::EmptyNote { .. } => None,
        })
        .flatten()
        .filter_map(|event| match event.value {
            ScoreEvent::PartMark(PartMark::Start {
                crescendo: direction,
            }) => {
                open = (direction == crescendo).then_some(event.span);
                selected = overlaps_any(ranges, event.span);
                None
            }
            ScoreEvent::PartMark(PartMark::End) => {
                let start = open.take()?;
                (selected || overlaps_any(ranges, event.span)).then(|| {
                    [
                        remove_token(source, start),
                        remove_token(source, event.span),
                    ]
                })
            }
            _ => {
                selected |= overlaps_any(ranges, event.span);
                None
            }
        })
        .collect()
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

#[cfg(test)]
#[path = "notation_mark_tests.rs"]
mod tests;
