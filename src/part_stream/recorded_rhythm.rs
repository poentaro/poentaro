use crate::ast::grouped::{NoteEvent, Score};
use crate::ast::parsed::Accidental;
use crate::source_edit::{ByteRange, RecordedRhythmEvent, RecordedRhythmEventKind};
use itertools::Itertools;

pub struct RecordedRhythmTake {
    pub source: String,
    pub onsets: Vec<Vec<ByteRange>>,
    pub playback: RhythmPlayback,
}

pub struct RhythmPlayback {
    pub onsets_seconds: Vec<f64>,
    pub duration_seconds: f64,
}

impl RecordedRhythmTake {
    /// Engrave captured onsets at a guide pitch so consecutive attacks stay
    /// visible even when the written version is an all-rest part.
    pub fn preview(
        &self,
        part: &str,
        first_measure: usize,
        last_measure: usize,
    ) -> Option<Vec<crate::renderer::new_types::SvgDocument>> {
        let mut source = self.source.clone();
        for fragments in self.onsets.iter().rev() {
            for (index, range) in fragments.iter().enumerate().rev() {
                let start = range.start_byte as usize;
                let end = range.end_byte as usize;
                let rest = self.source.get(start..end)?;
                let (head, extension) = rest.split_once(' ').unwrap_or((rest, ""));
                let Some(suffix) = head.strip_prefix('0') else {
                    continue;
                };
                let tie = if index + 1 < fragments.len() { "~" } else { "" };
                let continuation = if extension.is_empty() { "" } else { " " };
                source.replace_range(
                    start..end,
                    &format!("1{suffix}{tie}{continuation}{extension}"),
                );
            }
        }
        let score = crate::compile(&source, "rhythm-preview.poentaro", &[]).ok()?;
        let mut range =
            crate::midi::build_measure_range_score(&score, first_measure, last_measure)?;
        crate::filters::apply_track_filter(&mut range, Some(&[part.to_owned()]));
        crate::document_render::render_rhythm_preview(&mut range, first_measure).ok()
    }
}

/// Fit the original pitches, in attack order, to the recorded onsets.
pub(super) fn recorded_chunks(
    score: &Score,
    part: &str,
    range: std::ops::RangeInclusive<usize>,
    rhythm: &[Vec<RecordedRhythmEvent>],
) -> Option<Vec<Vec<String>>> {
    use RecordedRhythmEventKind::{Continuation, Onset, Silence};

    let mut ongoing_tie = false;
    let mut pitches = score
        .measures
        .get(range)?
        .iter()
        .flat_map(|measure| &measure.parts)
        .filter(|row| row.name().is_some_and(|name| name == part))
        .flat_map(|row| &row.slice().notes.events)
        .filter_map(|event| match event {
            NoteEvent::Note(note) => {
                let continuation = std::mem::replace(&mut ongoing_tie, note.tie_to_next());
                (!continuation).then_some(note)
            }
            _ => {
                ongoing_tie = false;
                None
            }
        });

    let mut pitch = None;
    let mut guide_pitch = false;
    let mut next = rhythm.iter().flatten().skip(1);
    Some(
        rhythm
            .iter()
            .map(|measure| {
                measure
                    .iter()
                    .map(|event| {
                        let tie = next.next().is_some_and(|event| event.kind == Continuation);
                        if event.kind == Onset {
                            pitch = pitches.next();
                            // A rest cannot carry a tie, so sustain a guide note when
                            // there is no written pitch for a cross-bar attack.
                            guide_pitch = pitch.is_none() && tie;
                        }
                        let (head, tie) = match (event.kind, pitch) {
                            (Onset | Continuation, Some(note)) => {
                                let accidental = match note.accidental {
                                    Accidental::Natural => "",
                                    Accidental::Sharp => "#",
                                    Accidental::Flat => "b",
                                };
                                let octave = if note.octave < 0 { "," } else { "'" };
                                (
                                    format!(
                                        "{}{accidental}{}",
                                        note.pitch.to_digit(),
                                        octave.repeat(note.octave.unsigned_abs() as usize)
                                    ),
                                    if tie { "~" } else { "" },
                                )
                            }
                            (Onset | Continuation, None) if guide_pitch => {
                                ("1".to_owned(), if tie { "~" } else { "" })
                            }
                            (Silence, _) | (_, None) => ("0".to_owned(), ""),
                        };
                        rhythm_token(&head, event.duration, tie)
                    })
                    .collect()
            })
            .collect(),
    )
}

fn rhythm_token(head: &str, duration: u32, tie: &str) -> String {
    let (suffix, extensions) = match duration % 4 {
        0 => ("", duration / 4 - 1),
        1 => ("=", duration / 4),
        2 => ("_", duration / 4),
        _ => ("_.", duration / 4),
    };
    format!("{head}{suffix}{tie}{}", " -".repeat(extensions as usize))
}

pub(super) struct RhythmClock(Vec<f64>);

impl RhythmClock {
    pub(super) fn new(
        score: &Score,
        first_measure: usize,
        last_measure: usize,
        durations: &[u32],
    ) -> Option<Self> {
        let range = crate::midi::build_measure_range_score(score, first_measure, last_measure)?;
        let timeline = crate::midi::PlaybackTimeline::new(&range.measures).ok()?;
        let boundaries = timeline
            .measure_start_ticks
            .iter()
            .copied()
            .tuple_windows()
            .zip(durations)
            .flat_map(|((start, end), &duration)| {
                (0..duration).map(move |offset| {
                    start
                        + ((u64::from(end - start) * u64::from(offset)) / u64::from(duration))
                            as u32
                })
            })
            .chain(timeline.measure_start_ticks.last().copied())
            .map(|tick| timeline.seconds_at(tick))
            .collect_vec();
        Some(Self(boundaries))
    }

    pub(super) fn score_onsets(&self, onsets: &[f64]) -> Vec<f64> {
        onsets
            .iter()
            .filter_map(|&onset| {
                let upper = self.0.partition_point(|&seconds| seconds <= onset);
                let lower = upper.checked_sub(1)?;
                let (start, end) = (*self.0.get(lower)?, *self.0.get(upper)?);
                Some(lower as f64 + (onset - start) / (end - start))
            })
            .collect()
    }

    pub(super) fn playback(&self, rhythm: &[Vec<RecordedRhythmEvent>]) -> Option<RhythmPlayback> {
        let mut onsets_seconds = Vec::new();
        let mut position = 0;
        for event in rhythm.iter().flatten() {
            if event.kind == RecordedRhythmEventKind::Onset {
                onsets_seconds.push(*self.0.get(position)?);
            }
            position += event.duration as usize;
        }
        Some(RhythmPlayback {
            onsets_seconds,
            duration_seconds: *self.0.last()?,
        })
    }
}
