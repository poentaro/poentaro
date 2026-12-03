use crate::ast::grouped::{GroupedNote, MultiPartMeasure, NoteEvent, Score};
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
        self.preview_with_latest_onset(part, first_measure, last_measure)
            .map(|(documents, _)| documents)
    }

    /// Return the engraving and the SVG identity of the latest attack.
    pub fn preview_with_latest_onset(
        &self,
        part: &str,
        first_measure: usize,
        last_measure: usize,
    ) -> Option<(
        Vec<crate::renderer::new_types::SvgDocument>,
        Option<crate::note_spans::NoteSourceSpan>,
    )> {
        let mut latest_start = self
            .onsets
            .last()
            .and_then(|fragments| fragments.first())
            .map(|range| range.start_byte as usize);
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
                let replacement = format!("1{suffix}{tie}{continuation}{extension}");
                if let Some(latest) = latest_start.as_mut().filter(|latest| start < **latest) {
                    *latest = *latest - rest.len() + replacement.len();
                }
                source.replace_range(start..end, &replacement);
            }
        }
        let score = crate::compile(&source, "rhythm-preview.poentaro", &[]).ok()?;
        let mut range =
            crate::midi::build_measure_range_score(&score, first_measure, last_measure)?;
        crate::filters::apply_track_filter(&mut range, Some(&[part.to_owned()]));
        let latest_onset = latest_start.and_then(|start| {
            crate::note_spans::collect_note_spans(&range, false)
                .spans
                .into_iter()
                .find(|span| span.start == Some(start))
        });
        let documents =
            crate::document_render::render_rhythm_preview(&mut range, first_measure).ok()?;
        Some((documents, latest_onset))
    }
}

pub struct RecordedRhythmBlocker {
    pub message: &'static str,
    pub can_replace_groups: bool,
}

/// Chords and connections that cross the selection edge always block a take.
/// Slurs and tuplets contained in the selection can be replaced with consent.
pub fn recorded_rhythm_blocker(
    score: &Score,
    part: &str,
    range: std::ops::RangeInclusive<usize>,
) -> Option<RecordedRhythmBlocker> {
    let before = part_events(score.measures.get(..*range.start())?, part);
    let inside = part_events(score.measures.get(range)?, part);
    let crosses = |test: fn(&NoteEvent) -> bool| {
        [before.last(), inside.last()]
            .into_iter()
            .flatten()
            .any(|event| test(event))
    };
    let (message, can_replace_groups) = if inside
        .iter()
        .any(|event| matches!(event, NoteEvent::Chord(_) | NoteEvent::Percussion(_)))
    {
        (
            "Record Rhythm can't keep the chords in these measures.",
            false,
        )
    } else if crosses(|event| matches!(event, NoteEvent::Note(note) if note.tie_to_next())) {
        (
            "A tie crosses the edge of these measures. Include the tied note in the selection.",
            false,
        )
    } else if crosses(|event| match event {
        NoteEvent::Note(note) => note.group_continuation > 0,
        NoteEvent::Rest(rest) => rest.group_continuation > 0,
        _ => false,
    }) {
        (
            "A slur crosses the edge of these measures. Include the whole slur in the selection.",
            false,
        )
    } else if inside.iter().any(|event| match event {
        NoteEvent::Note(note) => note.group_membership > 0 || note.tuplet.is_some(),
        NoteEvent::Rest(rest) => rest.group_membership > 0 || rest.tuplet.is_some(),
        _ => false,
    }) {
        (
            "Applying a take will replace the existing slurs or tuplets in these measures.",
            true,
        )
    } else {
        return None;
    };
    Some(RecordedRhythmBlocker {
        message,
        can_replace_groups,
    })
}

fn part_events<'a>(measures: &'a [MultiPartMeasure], part: &str) -> Vec<&'a NoteEvent> {
    measures
        .iter()
        .flat_map(|measure| &measure.parts)
        .filter(|row| row.name().is_some_and(|name| name == part))
        .flat_map(|row| &row.slice().notes.events)
        .collect()
}

/// The accent and fermata written on `note`, copied from `source` so a
/// timed fermata keeps its `+N`.
fn note_marks(source: &str, note: &GroupedNote) -> String {
    let token = source
        .get(note.event_span.start..note.event_span.end)
        .unwrap_or_default();
    let fermata = token.find('^').map_or("", |at| {
        let rest = &token[at + 1..];
        let timed = rest.strip_prefix('+').map_or(0, |digits| {
            1 + digits.chars().take_while(char::is_ascii_digit).count()
        });
        &token[at..at + 1 + timed]
    });
    format!("{}{fermata}", if note.accent { ">" } else { "" })
}

/// Preserve a dotted eighth on the beat by splitting the next attack at
/// the beat boundary. Show the midpoint of 4/4 with a tie when necessary.
pub(super) fn normalize_recorded_rhythm(
    rhythm: &mut [Vec<RecordedRhythmEvent>],
    score: &Score,
    first_measure: usize,
) {
    use crate::grouping::HALF_BAR_BOUNDARY;
    use RecordedRhythmEventKind::{Continuation, Silence};

    let common_time = score
        .measures
        .iter()
        .scan(true, |common_time, measure| {
            if let Some(time) = &measure.time_signature {
                *common_time = time.numerator == 4 && time.denominator == 4;
            }
            Some(*common_time)
        })
        .skip(first_measure);
    for (measure, common_time) in rhythm.iter_mut().zip(common_time) {
        if !common_time {
            continue;
        }
        let mut position = 0;
        let mut needs_sixteenth = false;
        *measure = measure
            .iter()
            .map(Some)
            .chain(std::iter::once(None))
            .tuple_windows()
            .filter_map(|(event, next)| event.map(|event| (event, next)))
            .flat_map(|(event, next)| {
                let split_at_start = needs_sixteenth && event.duration > 1;
                let start = position + u32::from(split_at_start);
                position += event.duration;
                let duration = position - start;
                let crosses_half_bar = (HALF_BAR_BOUNDARY - 2..HALF_BAR_BOUNDARY).contains(&start);
                let dotted_head = event.kind != Silence && duration % 4 == 3;
                let on_beat = start % 4 == 0;
                let split_at_end = dotted_head && on_beat && (duration != 3 || next.is_none());
                let head_duration = if dotted_head && crosses_half_bar {
                    HALF_BAR_BOUNDARY - start
                } else {
                    duration - u32::from(split_at_end)
                };
                needs_sixteenth = event.kind != Silence && on_beat && head_duration == 3;

                let sixteenth = split_at_start.then_some(RecordedRhythmEvent {
                    duration: 1,
                    kind: event.kind,
                });
                let continuation = if event.kind == Silence {
                    Silence
                } else {
                    Continuation
                };
                let head = RecordedRhythmEvent {
                    duration: head_duration,
                    kind: sixteenth.map_or(event.kind, |_| continuation),
                };
                let tail = (head_duration < duration).then_some(RecordedRhythmEvent {
                    duration: duration - head_duration,
                    kind: continuation,
                });
                sixteenth
                    .into_iter()
                    .chain(std::iter::once(head))
                    .chain(tail)
            })
            .collect();
    }
}

/// Fit the original pitches, in attack order, to the recorded onsets.
pub(super) fn recorded_chunks(
    source: &str,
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
            .enumerate()
            .map(|(index, measure)| {
                let barline_onset = rhythm
                    .get(index + 1)
                    .and_then(|measure| measure.first())
                    .filter(|event| event.kind == Continuation)
                    .and_then(|_| measure.iter().rposition(|event| event.kind == Onset));
                measure
                    .iter()
                    .enumerate()
                    .map(|(index, event)| {
                        let tie = next.next().is_some_and(|event| event.kind == Continuation);
                        if event.kind == Onset {
                            pitch = pitches.next();
                            // A rest cannot carry a tie, so sustain a guide note when
                            // there is no written pitch for a cross-bar attack.
                            guide_pitch = pitch.is_none() && barline_onset == Some(index);
                        }
                        let marks = match (event.kind, pitch) {
                            (Onset, Some(note)) => note_marks(source, note),
                            _ => String::new(),
                        };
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
                        rhythm_token(&head, event.duration, &format!("{marks}{tie}"))
                    })
                    .collect()
            })
            .collect(),
    )
}

/// `head` held for `duration` quarter-beats, with `suffix` (marks and tie)
/// after its duration suffix.
fn rhythm_token(head: &str, duration: u32, suffix_marks: &str) -> String {
    let (suffix, extensions) = match duration % 4 {
        0 => ("", duration / 4 - 1),
        1 => ("=", duration / 4),
        2 => ("_", duration / 4),
        _ => ("_.", duration / 4),
    };
    format!(
        "{head}{suffix}{suffix_marks}{}",
        " -".repeat(extensions as usize)
    )
}

pub(super) struct RhythmClock {
    /// The playback time, in seconds, of each quarter-beat boundary.
    boundaries: Vec<f64>,
}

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
        Some(Self { boundaries })
    }

    pub(super) fn score_onsets(&self, onsets: &[f64]) -> Vec<f64> {
        onsets
            .iter()
            .filter_map(|&onset| {
                let upper = self.boundaries.partition_point(|&seconds| seconds <= onset);
                let lower = upper.checked_sub(1)?;
                let (start, end) = (*self.boundaries.get(lower)?, *self.boundaries.get(upper)?);
                Some(lower as f64 + (onset - start) / (end - start))
            })
            .collect()
    }

    pub(super) fn playback(&self, rhythm: &[Vec<RecordedRhythmEvent>]) -> Option<RhythmPlayback> {
        let mut onsets_seconds = Vec::new();
        let mut position = 0;
        for event in rhythm.iter().flatten() {
            if event.kind == RecordedRhythmEventKind::Onset {
                onsets_seconds.push(*self.boundaries.get(position)?);
            }
            position += event.duration as usize;
        }
        Some(RhythmPlayback {
            onsets_seconds,
            duration_seconds: *self.boundaries.last()?,
        })
    }
}
