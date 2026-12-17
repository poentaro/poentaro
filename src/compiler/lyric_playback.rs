use std::collections::HashMap;

use super::expanded_order::ExpandedOrder;
use super::types::{ArcKind, ElementContent, MeasureBlock, PlaybackNote, SlurSpan};
use super::{MeasureSource, PartCrossState};
use crate::ast::grouped::{LyricsSlice, MultiPartMeasure, NoteEvent};

/// The notes a lyric part's syllables light up with during playback.
#[derive(Debug, Clone)]
pub(super) struct LyricPlayback {
    /// The singer's first event this measure.
    first: PlaybackNote,
    /// Set when the singer stands in for the paired part, which is hidden:
    /// the singer's note events by start column, since its event indices
    /// differ from the paired part's.
    stand_in_events: Option<HashMap<u32, usize>>,
}

impl LyricPlayback {
    /// The note under a syllable placed on the paired part's event
    /// `event_index`, at `column`.
    pub(super) fn note_at(&self, event_index: usize, column: u32) -> Option<PlaybackNote> {
        let event_index = match &self.stand_in_events {
            Some(events) => *events.get(&column)?,
            None => event_index,
        };
        Some(PlaybackNote {
            note_id: self.first.note_id + event_index,
            ..self.first
        })
    }
}

/// Each part's [`LyricPlayback`] this measure; `None` for a part without
/// lyrics, or whose singers are all hidden.
pub(super) fn lyric_playbacks(
    source: MeasureSource<'_>,
    measure: &MultiPartMeasure,
    states: &[PartCrossState],
) -> Vec<Option<LyricPlayback>> {
    measure
        .parts
        .iter()
        .map(|part| {
            let lyrics = part.slice().lyrics.as_ref()?;
            let paired = position_of(measure, &lyrics.target_name);
            let singer = paired.or_else(|| stand_in(measure, lyrics))?;
            Some(LyricPlayback {
                first: PlaybackNote {
                    source_part_index: source.part_index(singer),
                    note_id: states.get(singer)?.next_note_id,
                    sequence_entry_index: source.sequence_entry_index,
                },
                stand_in_events: match paired {
                    Some(_) => None,
                    None => Some(note_events_by_column(measure, singer)),
                },
            })
        })
        .collect()
}

fn position_of(measure: &MultiPartMeasure, name: &String) -> Option<usize> {
    measure
        .parts
        .iter()
        .position(|part| part.name() == Some(name))
}

/// The bottommost shown part the words are sung on that has a note here.
fn stand_in(measure: &MultiPartMeasure, lyrics: &LyricsSlice) -> Option<usize> {
    lyrics
        .sung_on
        .iter()
        .filter_map(|name| position_of(measure, name))
        .filter(|&index| !note_events_by_column(measure, index).is_empty())
        .max()
}

fn note_events_by_column(measure: &MultiPartMeasure, part: usize) -> HashMap<u32, usize> {
    let events = measure
        .parts
        .get(part)
        .map_or(&[][..], |part| part.slice().notes.events.as_slice());
    events
        .iter()
        .enumerate()
        .scan(0, |next_column, (index, event)| {
            let column = *next_column;
            *next_column += event.duration();
            Some((column, index, event))
        })
        .filter(|(_, _, event)| matches!(event, NoteEvent::Note(_) | NoteEvent::Chord(_)))
        .map(|(column, index, _)| (column, index))
        .collect()
}

/// Links a syllable at a melodic slur's opening to the remaining note cursors.
/// Do this before rest merging changes the slurs' measure indices.
pub(super) fn link_slurred_lyrics(
    blocks: &mut [MeasureBlock],
    spans: &[SlurSpan],
    order: Option<&ExpandedOrder<'_>>,
) {
    let mut ends = HashMap::new();
    for span in spans.iter().filter(|span| span.kind == ArcKind::Slur) {
        let end = (span.to_measure, span.to_column);
        ends.entry((span.from_measure, span.part_index, span.from_column))
            .and_modify(|furthest| *furthest = end.max(*furthest))
            .or_insert(end);
    }

    let continuations: HashMap<_, _> = ends
        .into_iter()
        .filter_map(|(start @ (measure, part, column), end)| {
            let mut notes = melodic_notes(blocks, measure, end.0, part, order)
                .filter(|(position, _)| *position >= (measure, column) && *position <= end);
            let (position, opening) = notes.next()?;
            if position != (measure, column) {
                return None;
            }
            let mut linked = vec![opening];
            linked.extend(notes.map(|(_, note)| note));
            linked.dedup();
            Some((start, linked))
        })
        .collect();

    for (measure, block) in blocks.iter_mut().enumerate() {
        for element in block.rows.iter_mut().flat_map(|row| &mut row.elements) {
            if let ElementContent::Lyric { playback_notes, .. } = &mut element.content {
                if let Some(opening) = playback_notes.first() {
                    let key = (measure, opening.source_part_index, element.column);
                    if let Some(linked) = continuations.get(&key) {
                        playback_notes.clone_from(linked);
                    }
                }
            }
        }
    }
}

fn melodic_notes<'a>(
    blocks: &'a [MeasureBlock],
    first_measure: usize,
    last_measure: usize,
    part: usize,
    order: Option<&'a ExpandedOrder<'_>>,
) -> impl Iterator<Item = ((usize, u32), PlaybackNote)> + 'a {
    (first_measure..=last_measure)
        .filter_map(move |measure| blocks.get(measure).map(|block| (measure, block)))
        .flat_map(move |(measure, block)| {
            block
                .rows
                .iter()
                .filter(move |row| row.source_part_index == part)
                .flat_map(|row| &row.elements)
                .filter_map(move |element| {
                    if !matches!(element.content, ElementContent::NoteHead { .. }) {
                        return None;
                    }
                    Some((
                        (measure, element.column),
                        PlaybackNote {
                            source_part_index: part,
                            note_id: element.note_id?,
                            sequence_entry_index: order
                                .and_then(|order| order.sequence_entry(measure)),
                        },
                    ))
                })
        })
}
