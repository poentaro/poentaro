use super::{PartSliceInput, PartSliceResult};
use crate::ast::grouped::LyricsSlice;
use crate::chord_lyric_placement::{place_chord_syllables, SyllableAnchor};
use crate::compiler::types::{ColumnElement, ElementContent};
use crate::lyric_slots::measure_lyric_slots;
use crate::pinyin::lyric_reading;

/// Compiles a lyric part's row: a `Lyric` element at the column of each of its
/// target's notes that takes a syllable, then the bar line. It has no arcs,
/// beams or tuplets of its own, and its note ids count the target's events the
/// same way the target's own compile does, so `(part, note_id)` of a syllable
/// names the note it is sung on.
pub(super) fn compile_lyrics_slice(
    lyrics: &LyricsSlice,
    input: &PartSliceInput,
) -> PartSliceResult {
    let playback_note_at = |event_index, column| {
        let playback = input.lyric_playback.as_ref()?;
        playback.note_at(event_index, column)
    };
    let measure_slots = measure_lyric_slots(&lyrics.target_events, lyrics.entering_tied);
    let syllable_elements: Vec<ColumnElement> = if lyrics.targets_chords {
        // Under a chord part the line places itself: brackets at the chord
        // attacks, other syllables spread between (see `chord_lyric_placement`).
        place_chord_syllables(&lyrics.target_events, &lyrics.syllables)
            .into_iter()
            .filter_map(|placed| {
                let syllable = lyrics.syllables.get(placed.syllable_index)?;
                Some(ColumnElement {
                    column: placed.column,
                    content: ElementContent::Lyric {
                        text: if syllable.bracketed {
                            format!("({})", syllable.text)
                        } else {
                            syllable.text.clone()
                        },
                        ruby: lyric_reading(syllable, input.show_pinyin),
                        note_id: placed.note_id(input.next_note_id),
                        playback_notes: match placed.anchor {
                            SyllableAnchor::Chord { event_index } => {
                                playback_note_at(event_index, placed.column)
                            }
                            SyllableAnchor::Floating { .. } => None,
                        }
                        .into_iter()
                        .collect(),
                    },
                    note_id: None,
                })
            })
            .collect()
    } else {
        measure_slots
            .slots
            .iter()
            .zip(&lyrics.syllables)
            .map(|(slot, syllable)| ColumnElement {
                column: slot.column,
                content: ElementContent::Lyric {
                    text: syllable.text.clone(),
                    ruby: lyric_reading(syllable, input.show_pinyin),
                    note_id: input.next_note_id + slot.event_index,
                    playback_notes: playback_note_at(slot.event_index, slot.column)
                        .into_iter()
                        .collect(),
                },
                note_id: None,
            })
            .collect()
    };
    let elements = syllable_elements
        .into_iter()
        .chain(std::iter::once(ColumnElement {
            column: measure_slots.end_column,
            content: ElementContent::BarLine,
            note_id: None,
        }))
        .collect();
    PartSliceResult {
        elements,
        final_pending_opens: Vec::new(),
        final_tie: measure_slots.exits_tied,
        final_tie_column: None,
        final_tie_measure: None,
        final_tie_note_id: None,
        final_next_note_id: input.next_note_id + lyrics.target_events.len(),
    }
}
