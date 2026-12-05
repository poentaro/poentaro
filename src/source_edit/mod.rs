mod anyx_edit;
mod anyx_part_edit;
mod measure_annotation;
mod metadata_edit;
pub use measure_annotation::{measure_annotation, set_measure_annotation};
mod notation_mark;
mod octave_shift;
mod pitch_keyboard;
mod pitch_reentry;
mod pitch_steps;
mod preset_edit;
mod range_edit;
mod recorded_rhythm;
mod slur_toggle;
mod tie_toggle;
pub use metadata_edit::{
    parse_metadata_fields, update_metadata_field, MetadataEdit, MetadataFields,
};
pub use notation_mark::{toggle_notation_mark, NotationMark};
pub use octave_shift::{shift_part_octave, shift_range_octave};
pub use pitch_keyboard::{pitch_keyboard, PitchKey, PitchKeyRow, PitchKeyboard, ReentryPitch};
pub use pitch_reentry::{
    pitch_input_playback_source, pitch_input_tone, reenter_pitch, reenter_rest,
};
pub use pitch_steps::{
    pitch_input_steps, remap_pitch_steps, PitchStep, PitchSteps, RecordedOnsets,
};
pub use preset_edit::{
    add_preset_section, follow_preset_rename, list_presets, new_preset_name_error,
    set_preset_part_shown, set_preset_part_soloed, update_preset_field, NewPreset, PartShown,
    PartSoloed, PresetEdit, PresetSummary,
};
pub use range_edit::{ByteRange, RangeEditResult};
pub use recorded_rhythm::{quantize_recorded_rhythm, RecordedRhythmEvent, RecordedRhythmEventKind};
pub use slur_toggle::toggle_range_slur;
pub use tie_toggle::toggle_range_tie;

use crate::ast::parsed::RangeInstrument;
use crate::parser::parts_parser::SourcePartMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartMode {
    Chords,
    Notes,
    Percussion,
    Follow { target: String },
    Lyrics { target: String },
}

impl PartMode {
    /// Builds a `PartMode` from the parser's [`SourcePartMode`] tag.
    /// `follow_target` is only consulted for `SourcePartMode::Follow`.
    pub fn from_source_mode(kind: SourcePartMode, follow_target: Option<String>) -> Self {
        match kind {
            SourcePartMode::Chords => Self::Chords,
            SourcePartMode::Notes => Self::Notes,
            SourcePartMode::Percussion => Self::Percussion,
            SourcePartMode::Follow => Self::Follow {
                target: follow_target.unwrap_or_default(),
            },
            SourcePartMode::Lyrics => Self::Lyrics {
                target: follow_target.unwrap_or_default(),
            },
        }
    }
}

/// A part's settings as its `parts` line writes them, with an omitted
/// volume/octave suffix read as its default. Round-trips through
/// [`update_part_declaration`], which omits a default-valued suffix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartSettings {
    pub mode: PartMode,
    /// The instrument whose range the part's notes are checked against;
    /// `None` when the line names none (a follow part then inherits its
    /// target's).
    pub range_instrument: Option<RangeInstrument>,
    /// The lowest and highest MIDI notes of the part's written `range`;
    /// both `None` when it writes none. A rewrite fills a missing bound
    /// from the instrument's range (or the other bound) and orders them.
    pub range_lowest: Option<u8>,
    pub range_highest: Option<u8>,
    /// The sound's GM program number (a GM percussion key on a percussion
    /// part); `None` when the line names no sound.
    pub program: Option<u8>,
    pub volume: u8,
    pub octave_offset: i8,
}

/// Rewrites the part declaring `abbreviation` to `settings`, with the volume and
/// octave offset clamped into [`crate::parser::parts_parser::PART_SETTING_LIMITS`];
/// `None` when there's no such part.
pub fn update_part_declaration(
    source: &str,
    abbreviation: &str,
    settings: &PartSettings,
) -> Option<String> {
    anyx_part_edit::update_part_declaration(source, abbreviation, settings)
}

#[cfg(test)]
mod tests;
