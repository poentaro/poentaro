//! A lyric part's measure: split out of `grouped.rs` to keep it under the
//! line limit, and re-exported from there.

use super::NoteEvent;
use crate::ast::parsed::Syllable;

/// What a lyric part carries for one measure instead of notes of its own.
///
/// The part's target is named rather than indexed so the link survives
/// filtering parts by name, and `target_events` is a copy of the target's
/// events for this measure so the lyric row lays out against the target's
/// columns even when the target itself is filtered out.
#[derive(Clone)]
pub struct LyricsSlice {
    /// Abbreviation of the part whose notes these lyrics sing along to this
    /// measure: of the parts they are sung on, the bottommost with a note
    /// here (see `lyric_paired_target`).
    pub target_name: String,
    /// The target's events this measure, which fix where syllables sit.
    pub target_events: Vec<NoteEvent>,
    /// The target's last note before this measure is tied into it, so its
    /// first note takes no syllable.
    pub entering_tied: bool,
    /// The target is a `chords` part: syllables are then placed by
    /// `chord_lyric_placement` instead of one per note slot.
    pub targets_chords: bool,
    /// Syllables, one per lyric slot of `target_events` (see
    /// `lyric_slots::measure_lyric_slots`); empty for no lyrics (`_`). Under a
    /// chord target there are no such slots: these are the line's syllables
    /// whole, in order, bracketed ones (`Syllable::bracketed`) tallied 1:1 with
    /// the target's `lyric_slots::chord_attacks` by the grouper.
    pub syllables: Vec<Syllable>,
    /// The measure group writes this part's line, even as `_`, rather than
    /// leaving it to be filled in.
    pub is_written: bool,
    /// Abbreviations of every part these syllables are sung on
    /// (`lyrics [S, A, T, B]`), in written order; `target_name` is one of them.
    pub sung_on: Vec<String>,
    /// Abbreviation of the bottommost of `sung_on`, whose row the lyric row
    /// is drawn under.
    pub drawn_under: String,
}
