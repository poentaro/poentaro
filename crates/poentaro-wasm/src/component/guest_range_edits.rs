//! Bodies for the `Guest` methods that edit or describe the editor's
//! selected byte ranges (octave shift, slur and tie toggles, the pitch
//! description). Kept at the exact by-value parameter types the `Guest`
//! trait requires (see `mod.rs`'s doc comment), so `needless_pass_by_value`
//! is relaxed here.
#![allow(clippy::needless_pass_by_value)]

use super::*;
pub(super) fn measure_annotation(source: String, measure: u32) -> Option<String> {
    poentaro::source_edit::measure_annotation(&source, measure as usize)
}

pub(super) fn set_measure_annotation(source: String, measure: u32, text: String) -> Option<String> {
    poentaro::source_edit::set_measure_annotation(&source, measure as usize, &text)
}

pub(super) fn shift_range_octave(
    source: String,
    ranges: Vec<ByteRange>,
    delta: i32,
) -> RangeEditResponse {
    edit_ranges(&source, ranges, |source, ranges| {
        poentaro::source_edit::shift_range_octave(source, ranges, delta as i8)
    })
}

pub(super) fn toggle_range_slur(source: String, ranges: Vec<ByteRange>) -> RangeEditResponse {
    edit_ranges(&source, ranges, poentaro::source_edit::toggle_range_slur)
}

pub(super) fn toggle_notation_mark(
    source: String,
    ranges: Vec<ByteRange>,
    mark: NotationMark,
) -> RangeEditResponse {
    use poentaro::source_edit::NotationMark as CoreMark;
    let mark = match mark {
        NotationMark::Fermata => CoreMark::Fermata,
        NotationMark::Accent => CoreMark::Accent,
        NotationMark::Breath => CoreMark::Breath,
        NotationMark::Ritardando => CoreMark::Ritardando,
        NotationMark::Accelerando => CoreMark::Accelerando,
        NotationMark::Crescendo => CoreMark::Crescendo,
        NotationMark::Diminuendo => CoreMark::Diminuendo,
    };
    edit_ranges(&source, ranges, |source, ranges| {
        poentaro::source_edit::toggle_notation_mark(source, ranges, mark)
    })
}

pub(super) fn toggle_range_tie(source: String, ranges: Vec<ByteRange>) -> RangeEditResponse {
    edit_ranges(&source, ranges, poentaro::source_edit::toggle_range_tie)
}

pub(super) fn list_pitch_input_spans(source: String) -> ListNoteSpansResponse {
    super::selection_span_conversion::list_note_spans_response_to_wit(
        crate::responses::list_pitch_input_spans_response(&source),
    )
}

#[cfg(feature = "midi")]
pub(super) fn list_pitch_input_timings(
    source: String,
    part: String,
    range: MeasureRangeIn,
    enabled_tracks: Option<Vec<String>>,
) -> Vec<NoteTiming> {
    let Ok(score) = poentaro::compile(&source, "pitch-preview.poentaro", &[]) else {
        return Vec::new();
    };
    poentaro::midi::note_timings_for_pitch_input(
        &score,
        range.start as usize,
        range.end as usize,
        &part,
        enabled_tracks.as_deref(),
    )
    .unwrap_or_default()
    .into_iter()
    .map(input_note_timing_to_wit)
    .collect()
}

#[cfg(feature = "midi")]
fn input_note_timing_to_wit(timing: poentaro::midi::NoteTiming) -> NoteTiming {
    NoteTiming {
        sequence_entry_index: timing.sequence_entry_index.map(|index| index as u32),
        measure_index: timing.measure_index as u32,
        source_part_index: timing.source_part_index as u32,
        note_id: timing.note_id as u32,
        start_s: timing.start_s,
        end_s: timing.end_s,
    }
}

#[cfg(not(feature = "midi"))]
pub(super) fn list_pitch_input_timings(
    _source: String,
    _part: String,
    _range: MeasureRangeIn,
    _enabled_tracks: Option<Vec<String>>,
) -> Vec<NoteTiming> {
    Vec::new()
}

#[cfg(feature = "midi")]
pub(super) fn render_pitch_input(
    source: String,
    part: String,
    range: MeasureRangeIn,
) -> Option<PitchInputPreview> {
    let poentaro::PitchInputRender { documents, spans } =
        poentaro::render_pitch_input(&source, &part, range.start as usize, range.end as usize)?;
    let ListNoteSpansResponse::Ok(spans) =
        super::selection_span_conversion::list_note_spans_response_to_wit(
            crate::responses::note_spans_response(Ok(spans)),
        )
    else {
        return None;
    };
    Some(PitchInputPreview {
        documents: documents
            .iter()
            .map(|document| {
                super::svg_flatten::svg_document_to_wit(
                    &crate::svg_types_convert::svg_document_to_out(document),
                )
            })
            .collect(),
        spans: spans.spans,
    })
}

#[cfg(not(feature = "midi"))]
pub(super) fn render_pitch_input(
    _source: String,
    _part: String,
    _range: MeasureRangeIn,
) -> Option<PitchInputPreview> {
    None
}

fn numbered_pitch(degree: PitchDegree) -> poentaro::ast::parsed::NumberedPitch {
    use poentaro::ast::parsed::NumberedPitch;
    match degree {
        PitchDegree::One => NumberedPitch::One,
        PitchDegree::Two => NumberedPitch::Two,
        PitchDegree::Three => NumberedPitch::Three,
        PitchDegree::Four => NumberedPitch::Four,
        PitchDegree::Five => NumberedPitch::Five,
        PitchDegree::Six => NumberedPitch::Six,
        PitchDegree::Seven => NumberedPitch::Seven,
    }
}

fn reentry_pitch(pitch: ReentryPitch) -> poentaro::source_edit::ReentryPitch {
    use poentaro::ast::parsed::Accidental;
    poentaro::source_edit::ReentryPitch {
        degree: numbered_pitch(pitch.degree),
        accidental: match pitch.accidental {
            PitchAccidental::Natural => Accidental::Natural,
            PitchAccidental::Sharp => Accidental::Sharp,
            PitchAccidental::Flat => Accidental::Flat,
        },
        octave: pitch.octave,
    }
}

pub(super) fn render_pitch_key(pitch: ReentryPitch) -> PitchKeyGlyph {
    let pitch = reentry_pitch(pitch);
    let poentaro::renderer::new_renderer::PitchKeyRender { document, label } =
        poentaro::renderer::new_renderer::render_pitch_key(
            &pitch.degree,
            &pitch.accidental,
            pitch.octave,
        );
    PitchKeyGlyph {
        document: super::svg_flatten::svg_document_to_wit(
            &crate::svg_types_convert::svg_document_to_out(&document),
        ),
        label,
    }
}

pub(super) fn pitch_input_playback_source(source: String, part: String) -> Option<String> {
    poentaro::source_edit::pitch_input_playback_source(&source, &part)
}

pub(super) fn pitch_input_tone(
    source: String,
    part: String,
    measure: u32,
    pitch: ReentryPitch,
) -> Option<u8> {
    poentaro::source_edit::pitch_input_tone(&source, &part, measure as usize, &reentry_pitch(pitch))
}

pub(super) fn reenter_pitch(
    source: String,
    part: String,
    ranges: Vec<ByteRange>,
    pitch: ReentryPitch,
    tie_fragments: bool,
) -> RangeEditResponse {
    let pitch = reentry_pitch(pitch);
    edit_ranges(&source, ranges, |source, ranges| {
        poentaro::source_edit::reenter_pitch(source, &part, ranges, &pitch, tie_fragments)
    })
}

pub(super) fn reenter_rest(
    source: String,
    part: String,
    ranges: Vec<ByteRange>,
) -> RangeEditResponse {
    edit_ranges(&source, ranges, |source, ranges| {
        poentaro::source_edit::reenter_rest(source, &part, ranges)
    })
}

pub(super) fn rhythm_recording_tail_timing(
    source: String,
    part: String,
    first_measure: u32,
) -> Option<RhythmRecordingTail> {
    #[cfg(feature = "midi")]
    {
        let timing =
            poentaro::part_stream::rhythm_recording_tail(&source, &part, first_measure as usize)?;
        Some(RhythmRecordingTail {
            last_written_measure: u32::try_from(timing.last_written_measure).ok()?,
            start_seconds: timing.start_seconds,
            measure_seconds: timing.measure_seconds,
            click_offsets_seconds: timing.click_offsets_seconds,
        })
    }
    #[cfg(not(feature = "midi"))]
    {
        let _ = (source, part, first_measure);
        None
    }
}

#[cfg(feature = "midi")]
pub(super) fn apply_recorded_rhythm(
    source: String,
    recording: RhythmRecording,
) -> Option<RhythmTake> {
    let grid = match recording.grid {
        RhythmGrid::Quarter => 4,
        RhythmGrid::Eighth => 2,
        RhythmGrid::Sixteenth => 1,
    };
    let take = poentaro::part_stream::apply_recorded_rhythm(
        &source,
        &recording.part,
        recording.first_measure as usize..=recording.last_measure as usize,
        &recording.onsets_seconds,
        grid,
        recording.stop_at_selection_end,
    )?;
    let preview = take
        .preview_with_playback(
            &recording.part,
            recording.first_measure as usize,
            take.last_measure,
        )
        .unwrap_or_default();
    Some(RhythmTake {
        last_measure: u32::try_from(take.last_measure).ok()?,
        preview: preview
            .documents
            .iter()
            .map(|document| {
                super::svg_flatten::svg_document_to_wit(
                    &crate::svg_types_convert::svg_document_to_out(document),
                )
            })
            .collect(),
        preview_timings: preview
            .timings
            .into_iter()
            .map(input_note_timing_to_wit)
            .collect(),
        latest_onset: preview.latest_onset.map(|span| NoteCellIn {
            source_part_index: span.source_part_index as u32,
            note_id: span.note_id as u32,
        }),
        playback: RhythmPlayback {
            onsets_seconds: take.playback.onsets_seconds,
            duration_seconds: take.playback.duration_seconds,
        },
        source: take.source,
        onsets: take
            .onsets
            .into_iter()
            .map(|onset| RhythmOnset {
                fragments: onset
                    .into_iter()
                    .map(|range| ByteRange {
                        start_byte: range.start_byte,
                        end_byte: range.end_byte,
                    })
                    .collect(),
            })
            .collect(),
    })
}

#[cfg(not(feature = "midi"))]
pub(super) fn apply_recorded_rhythm(
    _source: String,
    _recording: RhythmRecording,
) -> Option<RhythmTake> {
    None
}

/// Runs a range edit with the guest's ranges and result.
fn edit_ranges(
    source: &str,
    ranges: Vec<ByteRange>,
    edit: impl FnOnce(
        &str,
        &[poentaro::source_edit::ByteRange],
    ) -> poentaro::source_edit::RangeEditResult,
) -> RangeEditResponse {
    let result = edit(source, &core_ranges(ranges));
    RangeEditResponse {
        source: result.source,
        ranges: result
            .ranges
            .into_iter()
            .map(|range| ByteRange {
                start_byte: range.start_byte as _,
                end_byte: range.end_byte as _,
            })
            .collect(),
    }
}

pub(super) fn describe_selection(
    source: String,
    ranges: Vec<ByteRange>,
) -> Option<PitchDescription> {
    use poentaro::pitch_description as description;
    description::describe_selection(&source, &core_ranges(ranges)).map(
        |described| match described {
            description::PitchDescription::Note(note) => PitchDescription::Note(NoteDescription {
                letter_name: note.letter_name,
            }),
            description::PitchDescription::Chord(chord) => {
                PitchDescription::Chord(ChordDescription {
                    chord_name: chord.chord_name,
                    tone_names: chord.tone_names,
                    bass_note: chord.bass_note,
                    guitar_diagram_svgs: chord.guitar_diagram_svgs,
                    piano_diagram_svg: chord.piano_diagram_svg,
                })
            }
        },
    )
}

fn core_ranges(ranges: Vec<ByteRange>) -> Vec<poentaro::source_edit::ByteRange> {
    ranges
        .into_iter()
        .map(|range| poentaro::source_edit::ByteRange {
            start_byte: range.start_byte as _,
            end_byte: range.end_byte as _,
        })
        .collect()
}
