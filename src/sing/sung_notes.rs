//! A singing part's notes in playback order, each with the syllable its
//! lyric part puts on it.

use poentaro_singer::{SungNote, SungSyllable};

use crate::ast::grouped::{NoteEvent, Notes, PartSlice, Score};
use crate::ast::parsed::{KeyChange, Syllable};
use crate::error::IrrecoverableError;
use crate::grouper::DEFAULT_VELOCITY;
use crate::lyric_slots::{measure_lyric_slots, MeasureTime};
use crate::midi::{duration_to_ticks, resolve_midi_note_with_accidental, PlaybackTimeline};

/// The notes `singer` (a notes part with a voice) sings across `score`
/// (already expanded to playback order), with the syllables of the lyric part
/// sung on it, each syllable on the note that starts when the part the
/// syllables are paired with takes it. A tie onto the same pitch lengthens
/// the note before it; a tie onto another pitch, or a slur onto a note no
/// syllable starts on, holds the syllable before.
pub fn sung_notes(score: &Score, singer: &str) -> Result<Vec<SungNote>, IrrecoverableError> {
    let timeline = PlaybackTimeline::new(&score.measures)?;
    let mut key = KeyChange::default();
    let mut tied = false;
    let mut slurred = false;
    let mut notes: Vec<SungNote> = Vec::new();

    for (measure, &measure_start) in score.measures.iter().zip(&timeline.measure_start_ticks) {
        if let Some(measure_key) = &measure.key {
            key = measure_key.clone();
        }
        let slices = measure
            .parts
            .iter()
            .map(|row| row.slice())
            .collect::<Vec<_>>();
        let Some(singer_slice) = slices
            .iter()
            .find(|slice| slice.name.as_deref() == Some(singer))
        else {
            tied = false;
            slurred = false;
            continue;
        };
        let lyrics = MeasureLyrics::sung_on(&slices, singer_slice);
        let mut offset_units = 0;
        let mut tick = measure_start;
        for (index, event) in singer_slice.notes.events.iter().enumerate() {
            let column = offset_units;
            let start_seconds = timeline.seconds_at(tick);
            tick += duration_to_ticks(event.duration(), singer_slice.resolution_multiplier);
            let end_seconds = timeline.seconds_at(tick);
            offset_units += event.duration();
            let NoteEvent::Note(note) = event else {
                tied = false;
                slurred = false;
                continue;
            };
            let midi = resolve_midi_note_with_accidental(
                &note.pitch,
                &note.accidental,
                note.octave + singer_slice.octave_offset,
                &key,
            );
            let continues_previous = tied && notes.last().is_some();
            match notes.last_mut() {
                Some(previous) if continues_previous && previous.midi == midi => {
                    previous.end_seconds = end_seconds;
                }
                _ => {
                    let syllable = if continues_previous {
                        SungSyllable::Held
                    } else {
                        lyrics.syllable_at(column, slurred && notes.last().is_some())
                    };
                    notes.push(SungNote {
                        start_seconds,
                        end_seconds,
                        midi,
                        gain: note_gain(&singer_slice.notes, index),
                        syllable,
                    });
                }
            }
            tied = note.tie_to_next();
            slurred = note.slur;
        }
    }
    Ok(notes)
}

fn note_gain(notes: &Notes, index: usize) -> f32 {
    let velocity = notes
        .attack_velocities
        .get(index)
        .copied()
        .unwrap_or(DEFAULT_VELOCITY);
    f32::from(velocity) / f32::from(DEFAULT_VELOCITY)
}

/// The syllables a singer sings in one measure, and when.
struct MeasureLyrics<'a> {
    syllables: &'a [Syllable],
    /// When each syllable is sung: at the lyric slots of the part the
    /// syllables are paired with, which may be another part of the choir.
    times: Vec<MeasureTime>,
    /// The singer's measure length, in its own columns.
    singer_length: u32,
}

impl<'a> MeasureLyrics<'a> {
    /// The lyrics among `slices` sung on `singer`.
    fn sung_on(slices: &[&'a PartSlice], singer: &PartSlice) -> Self {
        let singer_length = singer.notes.events.iter().map(NoteEvent::duration).sum();
        let Some(lyrics) = slices
            .iter()
            .filter_map(|slice| slice.lyrics.as_ref())
            .find(|lyrics| {
                lyrics
                    .sung_on
                    .iter()
                    .any(|name| Some(name) == singer.name.as_ref())
            })
        else {
            return MeasureLyrics {
                syllables: &[],
                times: Vec::new(),
                singer_length,
            };
        };
        let slots = measure_lyric_slots(&lyrics.target_events, lyrics.entering_tied);
        MeasureLyrics {
            syllables: &lyrics.syllables,
            times: slots
                .slots
                .iter()
                .map(|slot| MeasureTime {
                    column: slot.column,
                    length: slots.end_column,
                })
                .collect(),
            singer_length,
        }
    }

    /// The syllable the singer's note starting at `column` sings. A note with
    /// no word of its own (no syllable starts on it, or the measure has no
    /// words) holds the one before when it's `slurred_on` to.
    fn syllable_at(&self, column: u32, slurred_on: bool) -> SungSyllable {
        let time = MeasureTime {
            column,
            length: self.singer_length,
        };
        let index = self
            .times
            .iter()
            .position(|syllable| syllable.same_as(time));
        let syllable = index.and_then(|index| self.syllables.get(index));
        if let Some(pinyin) = syllable.and_then(|syllable| syllable.pinyin.as_ref()) {
            return SungSyllable::Pinyin(pinyin.numbered());
        }
        match syllable.map(|syllable| syllable.text.as_str()) {
            Some("-") => SungSyllable::Held,
            Some(text) if !text.is_empty() => SungSyllable::Word(text.to_string()),
            _ if slurred_on => SungSyllable::Held,
            _ => SungSyllable::Silent,
        }
    }
}

#[cfg(test)]
#[path = "sung_notes_tests.rs"]
mod tests;
