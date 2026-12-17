//! What the page shows as the video plays: the notes and syllables that
//! light up, and the jumps that keep the line being played near the top.

use std::collections::HashMap;

use itertools::Itertools;

use super::VideoClock;
use crate::midi::NoteTiming;
use crate::renderer::new_types::{SvgDocument, SvgElement, SvgKind, Tag};

/// How far down the frame the line being played sits, as a share of the
/// frame's height: low enough to still see where the last line ended.
const PLAYING_LINE_SHARE: f32 = 0.22;

/// Tops closer than this are the same line.
const SAME_LINE_PT: f32 = 0.5;

/// A box on the page, in points, lit from `start_s` to `end_s`.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorSpan {
    pub start_s: f64,
    pub end_s: f64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// From `at_s`, the page's `y` is at the top of the frame, in points.
#[derive(Debug, Clone, PartialEq)]
pub struct PageJump {
    pub at_s: f64,
    pub y: f32,
}

pub(super) struct Scene {
    pub(super) cursor_spans: Vec<CursorSpan>,
    pub(super) page_jumps: Vec<PageJump>,
}

struct Line {
    top: f32,
    bottom: f32,
}

/// The lines of music on a page, top to bottom.
pub(super) struct PageLines(Vec<Line>);

impl PageLines {
    pub(super) fn of(page: &SvgDocument) -> Self {
        let measures = page
            .elements
            .iter()
            .filter_map(tagged_rect)
            .filter(|rect| matches!(rect.tag, Tag::Measure { .. }))
            .sorted_by(|a, b| a.y.total_cmp(&b.y));
        PageLines(
            measures
                .map(|rect| Line {
                    top: rect.y,
                    bottom: rect.y + rect.height,
                })
                .coalesce(|line, next| {
                    if next.top - line.top < SAME_LINE_PT {
                        Ok(Line {
                            bottom: line.bottom.max(next.bottom),
                            ..line
                        })
                    } else {
                        Err((line, next))
                    }
                })
                .collect(),
        )
    }

    pub(super) fn tallest_pt(&self) -> f32 {
        self.0
            .iter()
            .map(|line| line.bottom - line.top)
            .fold(0.0, f32::max)
    }

    fn index_at(&self, y: f32) -> Option<usize> {
        self.0.iter().rposition(|line| line.top <= y + SAME_LINE_PT)
    }

    /// Where the page scrolls to show line `index`. It stays at the top,
    /// title and all, for as long as the first line fits there.
    fn scroll_y(&self, index: usize, page_height: f32, frame_height: f32) -> f32 {
        let Some(line) = self.0.get(index) else {
            return 0.0;
        };
        if index == 0 && line.bottom <= frame_height {
            return 0.0;
        }
        let above = (frame_height * PLAYING_LINE_SHARE)
            .min(frame_height - (line.bottom - line.top))
            .max(0.0);
        (line.top - above).min(page_height - frame_height).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NoteKey {
    source_part_index: usize,
    note_id: usize,
    sequence_entry_index: Option<usize>,
}

struct TaggedRect<'a> {
    tag: &'a Tag,
    /// Lights up with its note, rather than taking clicks.
    is_cursor: bool,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// The invisible rect a tagged group holds, if `element` is one.
fn tagged_rect(element: &SvgElement) -> Option<TaggedRect<'_>> {
    let SvgKind::Group {
        children,
        tag: Some(tag),
    } = &element.kind
    else {
        return None;
    };
    let [rect] = children.as_slice() else {
        return None;
    };
    let (width, height, is_cursor) = match &rect.kind {
        SvgKind::PlaybackCursorRect { width, height } => (*width, *height, true),
        SvgKind::TransparentRect { width, height, .. } => (*width, *height, false),
        _ => return None,
    };
    Some(TaggedRect {
        tag,
        is_cursor,
        x: rect.x,
        y: rect.y,
        width,
        height,
    })
}

fn note_key(tag: &Tag) -> Option<NoteKey> {
    match tag {
        Tag::Note {
            source_part_index,
            note_id,
            sequence_entry_index,
        }
        | Tag::PlaybackLyric {
            source_part_index,
            note_id,
            sequence_entry_index,
        } => Some(NoteKey {
            source_part_index: *source_part_index,
            note_id: *note_id,
            sequence_entry_index: *sequence_entry_index,
        }),
        _ => None,
    }
}

pub(super) fn scene(
    page: &SvgDocument,
    note_timings: &[NoteTiming],
    clock: &VideoClock,
    frame_height: f32,
) -> Scene {
    let rects: HashMap<NoteKey, Vec<TaggedRect>> = page
        .elements
        .iter()
        .filter_map(tagged_rect)
        .filter(|rect| rect.is_cursor)
        .filter_map(|rect| Some((note_key(rect.tag)?, rect)))
        .into_group_map();
    let cursor_spans = note_timings
        .iter()
        .sorted_by(|a, b| a.start_s.total_cmp(&b.start_s))
        .flat_map(|timing| {
            let key = NoteKey {
                source_part_index: timing.source_part_index,
                note_id: timing.note_id,
                sequence_entry_index: timing.sequence_entry_index,
            };
            let start_s = clock.video_time(timing.start_s);
            let end_s = clock.video_time(timing.end_s);
            rects
                .get(&key)
                .into_iter()
                .flatten()
                .map(move |rect| CursorSpan {
                    start_s,
                    end_s,
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    height: rect.height,
                })
        })
        .collect_vec();
    let page_jumps = page_jumps(&cursor_spans, &PageLines::of(page), |lines, index| {
        lines.scroll_y(index, page.height_pt, frame_height)
    });
    Scene {
        cursor_spans,
        page_jumps,
    }
}

/// One jump per line that starts playing away from where the page is. The
/// page starts at its top.
fn page_jumps(
    cursor_spans: &[CursorSpan],
    lines: &PageLines,
    scroll_y: impl Fn(&PageLines, usize) -> f32,
) -> Vec<PageJump> {
    // A note tied over a line break has a box on both lines, so each time
    // only its topmost box says which line is starting.
    let line_starts = cursor_spans
        .iter()
        .chunk_by(|span| span.start_s)
        .into_iter()
        .filter_map(|(at_s, spans)| {
            let top = spans.map(|span| span.y).min_by(f32::total_cmp)?;
            Some(PageJump {
                at_s,
                y: scroll_y(lines, lines.index_at(top)?),
            })
        })
        .collect_vec();
    std::iter::once(PageJump { at_s: 0.0, y: 0.0 })
        .chain(line_starts)
        .dedup_by(|jump, next| jump.y == next.y)
        .skip(1)
        .collect()
}
