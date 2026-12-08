use std::collections::HashMap;

use super::expanded_order::ExpandedOrder;
use super::types::{ArcKind, ElementContent, MeasureBlock, PlaybackNote, SlurSpan};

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
