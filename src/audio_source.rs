use crate::ast::grouped::Score;
use crate::error::IrrecoverableError;
use crate::parser::parts_parser::InstrumentInfo;
use crate::{apply_track_filter, compile};

/// The score as it plays: parsed, grouped, filtered to `enabled_tracks`
/// (all parts when `None`, none when empty) and expanded to playback order.
#[cfg(feature = "midi")]
fn playback_score(
    source: &str,
    filename: &str,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<Score, IrrecoverableError> {
    playback_score_keeping(source, filename, instruments, |_| {
        enabled_tracks.map(<[String]>::to_vec)
    })
}

/// [`playback_score`] keeping the parts `kept` chooses from the compiled,
/// unfiltered score.
#[cfg(feature = "midi")]
fn playback_score_keeping(
    source: &str,
    filename: &str,
    instruments: &[InstrumentInfo],
    kept: impl FnOnce(&Score) -> Option<Vec<String>>,
) -> Result<Score, IrrecoverableError> {
    let mut score = compile(source, filename, instruments)?;
    let tracks = kept(&score);
    apply_track_filter(&mut score, tracks.as_deref());
    crate::midi::expand_navigation(&score)
}

/// What the exported audio of the same arguments sings (see
/// [`crate::sing::singing_plan`]); no parts when nothing sings. Sing it with
/// `poentaro_singer::sing` and pass the samples back as `vocals`.
#[cfg(feature = "wav")]
pub fn singing_plan_from_source_filtered(
    source: &str,
    filename: &str,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<crate::sing::SingingPlan, IrrecoverableError> {
    // What plays is what is visible here, so a lyric part never brings in a
    // singer that doesn't play.
    let score = playback_score_keeping(source, filename, instruments, |score| {
        crate::sing::singing_tracks(score, enabled_tracks, enabled_tracks)
    })?;
    crate::sing::singing_plan(&score, crate::wav::SAMPLE_RATE)
}

/// `score` as the synth plays it: the singing parts are sung instead (see
/// [`crate::sing::silence_singing_parts`]).
#[cfg(feature = "wav")]
pub(crate) fn instruments_only(mut score: Score) -> Score {
    crate::sing::silence_singing_parts(&mut score);
    score
}

/// One whole-score audio export: the source, filtered to `enabled_tracks`
/// (all parts when `None`, none when empty), with `vocals` mixed in.
#[cfg(feature = "wav")]
pub struct AudioExport<'a> {
    pub source: &'a str,
    pub filename: &'a str,
    pub enabled_tracks: Option<&'a [String]>,
    pub sf2_bytes: &'a [u8],
    pub instruments: &'a [InstrumentInfo],
    /// Mono samples from `poentaro_singer::sing`; empty when nothing sings.
    pub vocals: &'a [f32],
}

/// Synthesize `export` as WAV bytes, with a click on every beat when
/// `metronome` is `true`.
#[cfg(feature = "wav")]
pub fn write_wav_from_source_filtered(
    export: &AudioExport,
    metronome: bool,
) -> Result<Vec<u8>, IrrecoverableError> {
    let score = playback_score(
        export.source,
        export.filename,
        export.enabled_tracks,
        export.instruments,
    )?;
    let midi_bytes = crate::midi::write_midi_with_metronome(&instruments_only(score), metronome)?;
    crate::wav::write_wav(&midi_bytes, export.sf2_bytes, None, export.vocals)
}

/// Synthesize `export` as MP3 bytes.
#[cfg(feature = "mp3")]
pub fn write_mp3_from_source_filtered(export: &AudioExport) -> Result<Vec<u8>, IrrecoverableError> {
    let score = playback_score(
        export.source,
        export.filename,
        export.enabled_tracks,
        export.instruments,
    )?;
    let midi_bytes = crate::midi::write_midi(&instruments_only(score))?;
    crate::wav::write_mp3(&midi_bytes, export.sf2_bytes, None, export.vocals)
}

/// A measure range to synthesize, plus how its end measure should be
/// resolved when it recurs later in the performance (due to a repeat/jump).
///
/// When `extend_to_last_occurrence` is `true`, the end measure is extended
/// through its last occurrence — this is what the web app's "play from
/// current measure" (which always passes the score's literal last written
/// measure as the range end) needs to follow the repeat to the true end.
/// When `false`, the range stops at the end measure's first occurrence at or
/// after the start — what an exact range selection (e.g. "play current
/// measure") needs to avoid overrunning into a later repeat/jump pass.
///
/// When `respect_sequence` is `false`, D.C./D.S. markers and `sequence`
/// (and any part omissions it applies) are ignored: the range plays exactly
/// as written. This is what "play current measure" needs — it always plays
/// what is written, regardless of how `sequence` might otherwise reorder
/// or omit parts for that measure's occurrence(s). "Play from current
/// measure" passes `true` so it follows `sequence` to the true end.
///
/// `sequence_entry_ranges`, when `Some`, names the exact `sequence`
/// entry/entries `range` refers to by their 0-based index into
/// `score.sequence` (the order entries are written in `sequence`) rather
/// than leaving `range`'s written measure indices to be resolved by
/// earliest/last-occurrence search. This is what the sequence-jump
/// toolbar's "play selected sequence range" needs: without it, a repeated
/// label (e.g. `A, B(-x), B`) can't be disambiguated, since every
/// occurrence of `B` shares the same written measure range and search
/// always finds the first one.
pub struct MeasureRangeSelection {
    pub range: std::ops::RangeInclusive<usize>,
    pub extend_to_last_occurrence: bool,
    pub respect_sequence: bool,
    pub sequence_entry_ranges: Option<Vec<std::ops::RangeInclusive<usize>>>,
}

/// Track-mute and clip-trim options for
/// [`write_wav_for_measure_range_from_source`], grouped into one param to
/// stay under the crate's argument-count limit.
#[cfg(feature = "wav")]
pub struct MeasureRangeAudioOptions<'a> {
    pub enabled_tracks: Option<&'a [String]>,
    /// Whether a click sounds on every beat (see [`crate::midi::write_midi_with_metronome`]).
    pub metronome: bool,
    /// Prepend one measure of clicks to an untrimmed WAV clip.
    pub count_in: bool,
    /// When `Some`, narrows the returned clip down to that elapsed-seconds
    /// window (plus a short release tail, sample-accurately faded at the
    /// cut points — see [`crate::wav::TrimWindow`]) instead of playing the
    /// range's full boundary measures — what the web app's "play
    /// selection" needs to play only the range-selected notes' actual time
    /// span. The boundary measures are still synthesized in full either
    /// way, since that's needed for correct tempo/key context and to leave
    /// room for the trimmed clip's own release tail.
    pub trim: Option<crate::wav::TrimWindow>,
    /// Mono samples from `poentaro_singer::sing` of
    /// [`singing_plan_for_measure_range_from_source`]; empty when nothing sings.
    pub vocals: &'a [f32],
}

/// The measures `selection` plays, as their own score starting at time zero
/// (see [`crate::midi::build_measure_range_score`]), keeping the parts
/// `kept` chooses from the compiled, unfiltered score; `None` for no
/// measures.
#[cfg(feature = "wav")]
fn measure_range_score(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    instruments: &[InstrumentInfo],
    kept: impl FnOnce(&Score) -> Option<Vec<String>>,
) -> Result<Option<Score>, IrrecoverableError> {
    let mut score = compile(source, filename, instruments)?;
    let tracks = kept(&score);
    apply_track_filter(&mut score, tracks.as_deref());
    let (score, start, end) = crate::midi::expand_for_measure_range(
        &score,
        *selection.range.start(),
        *selection.range.end(),
        selection.extend_to_last_occurrence,
        selection.respect_sequence,
        selection.sequence_entry_ranges.as_deref(),
    )?;
    Ok(crate::midi::build_measure_range_score(&score, start, end))
}

/// What the measure-range audio of the same arguments sings, like
/// [`singing_plan_from_source_filtered`] for the whole score. Its singing
/// parts sing whenever their notes or their lyrics are enabled (see
/// [`crate::sing::singing_tracks`]); a lyric part only brings in
/// `visible_tracks` (every part when `None`).
#[cfg(feature = "wav")]
pub fn singing_plan_for_measure_range_from_source(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    enabled_tracks: Option<&[String]>,
    visible_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<crate::sing::SingingPlan, IrrecoverableError> {
    let kept = |score: &Score| crate::sing::singing_tracks(score, enabled_tracks, visible_tracks);
    match measure_range_score(source, filename, selection, instruments, kept)? {
        Some(score) => crate::sing::singing_plan(&score, crate::wav::SAMPLE_RATE),
        None => Ok(crate::sing::SingingPlan {
            sample_rate: crate::wav::SAMPLE_RATE,
            parts: Vec::new(),
        }),
    }
}

#[cfg(feature = "wav")]
fn measure_range_midi(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    options: &MeasureRangeAudioOptions,
    instruments: &[InstrumentInfo],
    count_in: bool,
) -> Result<(Vec<u8>, f64), IrrecoverableError> {
    let kept = |_: &Score| options.enabled_tracks.map(<[String]>::to_vec);
    match measure_range_score(source, filename, selection, instruments, kept)? {
        Some(score) => {
            crate::midi::write_playback_midi(&instruments_only(score), options.metronome, count_in)
        }
        None => Ok((Vec::new(), 0.0)),
    }
}

/// Parse, group, optionally filter tracks, and synthesize WAV for a consecutive measure range.
///
/// Returns the WAV and the offset in seconds to the start of the score.
#[cfg(feature = "wav")]
pub fn write_wav_for_measure_range_from_source(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    options: &MeasureRangeAudioOptions,
    sf2_bytes: &[u8],
    instruments: &[InstrumentInfo],
) -> Result<(Vec<u8>, f64), IrrecoverableError> {
    let (midi, count_in_seconds) = measure_range_midi(
        source,
        filename,
        selection,
        options,
        instruments,
        options.count_in && options.trim.is_none(),
    )?;
    let delayed_vocals;
    let vocals = if count_in_seconds > 0.0 && !options.vocals.is_empty() {
        let offset = (count_in_seconds * f64::from(crate::wav::SAMPLE_RATE)).round() as usize;
        let mut padded = vec![0.0; offset];
        padded.extend_from_slice(options.vocals);
        delayed_vocals = padded;
        &delayed_vocals
    } else {
        options.vocals
    };
    let wav = crate::wav::write_wav(&midi, sf2_bytes, options.trim, vocals)?;
    Ok((wav, count_in_seconds))
}

/// Parse, group, optionally filter tracks, and synthesize MP3 for a consecutive measure range.
///
/// Returns the WAV and the offset in seconds to the start of the score.
#[cfg(feature = "mp3")]
pub fn write_mp3_for_measure_range_from_source(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    options: &MeasureRangeAudioOptions,
    sf2_bytes: &[u8],
    instruments: &[InstrumentInfo],
) -> Result<Vec<u8>, IrrecoverableError> {
    let (midi_bytes, _) =
        measure_range_midi(source, filename, selection, options, instruments, false)?;
    crate::wav::write_mp3(&midi_bytes, sf2_bytes, options.trim, options.vocals)
}

/// Parse, group, optionally filter tracks, and compute the elapsed-seconds
/// offset of each measure boundary in playback order (length = playback
/// measure count + 1; the last entry is the total duration), following
/// `sequence`/D.C.-al-Coda-Fine navigation the same way the actual audio
/// does (see [`crate::midi::expand_navigation`]).
#[cfg(feature = "midi")]
pub fn measure_start_times_from_source(
    source: &str,
    filename: &str,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<Vec<f64>, IrrecoverableError> {
    let mut score = compile(source, filename, instruments)?;
    apply_track_filter(&mut score, enabled_tracks);
    let score = crate::midi::expand_navigation(&score)?;
    crate::midi::measure_start_times_seconds(&score)
}

/// Parse, group, optionally filter tracks, and compute the elapsed-seconds
/// start/end of every sounding note/rest, keyed by `(source_part_index,
/// note_id)`. Used to drive the SVG preview's per-part, per-note playback
/// cursor (see [`crate::midi::NoteTiming`]).
///
/// Follows the same `sequence`/D.C.-al-Coda-Fine playback order as the
/// actual audio (see [`crate::midi::note_timings_seconds`]), so a repeated
/// or reordered written note is highlighted every time it's actually heard,
/// not just its first pass.
///
/// `visible_tracks` must be the part-visibility toggle's own state (the same
/// set physically removed before the rendered SVG's own `compile()` call —
/// see [`crate::filters::apply_track_filter`]), so `note_id`s and block
/// structure (e.g. a `MultiMeasureRest` run only created once a sibling
/// part's notes are hidden) agree with the rendered SVG's `data-note-id`.
/// `enabled_tracks` separately mutes playback down to a further, possibly
/// narrower subset of those visible parts for this one call only (e.g. the
/// web app's note range-select playback) without affecting `source_part_index`
/// or block structure — see [`crate::midi::note_timings_seconds`].
#[cfg(feature = "midi")]
pub fn note_timings_from_source(
    source: &str,
    filename: &str,
    visible_tracks: Option<&[String]>,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<Vec<crate::midi::NoteTiming>, IrrecoverableError> {
    let score = compile(source, filename, instruments)?;
    // `score` is deliberately left unfiltered here: `note_timings_seconds`
    // applies `visible_tracks`/`enabled_tracks` itself, resolving each kept
    // note's `source_part_index` against the visibility-filtered score (see
    // `visible_score`) rather than the fully unfiltered written one.
    crate::midi::note_timings_seconds(&score, visible_tracks, enabled_tracks)
}

/// Same as [`note_timings_from_source`], but scoped to a measure range and
/// relative to the start of that range (`start_s`/`end_s` are seconds from
/// the start of the clip [`write_wav_for_measure_range_from_source`]
/// produces for the same range, not from the start of the whole piece).
///
/// See [`MeasureRangeSelection`] for `extend_to_last_occurrence` and
/// `respect_sequence`, and [`note_timings_from_source`] for how
/// `visible_tracks` differs from `enabled_tracks`.
#[cfg(feature = "midi")]
pub fn note_timings_for_range_from_source(
    source: &str,
    filename: &str,
    selection: &MeasureRangeSelection,
    visible_tracks: Option<&[String]>,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<Vec<crate::midi::NoteTiming>, IrrecoverableError> {
    let score = compile(source, filename, instruments)?;
    // As in `note_timings_from_source`, `score` stays unfiltered — filtering
    // happens inside `note_timings_seconds_for_range`/`_for_literal_range` so
    // `source_part_index` keeps its true visibility-filtered value.
    let (_, start_pos, end_pos) = crate::midi::expand_for_measure_range(
        &score,
        *selection.range.start(),
        *selection.range.end(),
        selection.extend_to_last_occurrence,
        selection.respect_sequence,
        selection.sequence_entry_ranges.as_deref(),
    )?;
    if !selection.respect_sequence {
        return crate::midi::note_timings_seconds_for_literal_range(
            &score,
            start_pos,
            end_pos,
            visible_tracks,
            enabled_tracks,
        );
    }
    crate::midi::note_timings_seconds_for_range(
        &score,
        start_pos,
        end_pos,
        selection.sequence_entry_ranges.as_deref(),
        visible_tracks,
        enabled_tracks,
    )
}

/// Parse, group, optionally filter tracks, and generate MIDI (SMF) bytes.
///
/// When `enabled_tracks` is `None`, all parts are included.
/// When `Some(tracks)` is empty, no parts are included.
#[cfg(feature = "midi")]
pub fn write_midi_from_source_filtered(
    source: &str,
    filename: &str,
    enabled_tracks: Option<&[String]>,
    instruments: &[InstrumentInfo],
) -> Result<Vec<u8>, IrrecoverableError> {
    crate::midi::write_midi(&playback_score(
        source,
        filename,
        enabled_tracks,
        instruments,
    )?)
}
