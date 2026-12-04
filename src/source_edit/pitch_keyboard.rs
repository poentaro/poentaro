//! The keys that type each pitch during Re-enter Pitches, laid out as a
//! Jankó (isomorphic) keyboard: each key to the right on a row is a whole
//! tone up, and the rows above and below sit a semitone off, so every scale
//! keeps the same shape wherever it starts.

use itertools::Itertools;

use crate::ast::parsed::{Accidental, NumberedPitch};

/// A pitch typed during pitch entry, spelled with sharps.
#[derive(Debug, Clone, PartialEq)]
pub struct ReentryPitch {
    pub degree: NumberedPitch,
    pub accidental: Accidental,
    pub octave: i8,
}

/// A key that types a pitch during pitch entry.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKey {
    pub key: char,
    pub pitch: ReentryPitch,
}

/// One row of keys, left to right, set in from the left edge by
/// `indent_half_keys` half-key widths, as on a typing keyboard.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKeyRow {
    pub indent_half_keys: u8,
    /// The row a semitone off this one (an index into the keyboard's rows):
    /// shifting the keyboard moves each pitch half a key along, into or out
    /// of that row.
    pub semitone_row: u8,
    pub keys: Vec<PitchKey>,
}

/// The pitch keys, moved `shift` semitones up (or down), and whether they
/// can move further. Rows run top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKeyboard {
    pub shift: i8,
    pub rows: Vec<PitchKeyRow>,
    pub can_shift_down: bool,
    pub can_shift_up: bool,
}

/// A key's place on the keyboard, in semitones above the home row's first key.
struct KeyPosition {
    key: char,
    semitones: i8,
}

/// A row of keys and where it sits against the home row.
struct RowLayout {
    keys: &'static [char],
    /// Semitones from the home row's first key to this row's first key.
    first_semitones: i8,
    indent_half_keys: u8,
    /// The row a semitone off this one. The home row has two; it pairs with
    /// the top row.
    semitone_row: u8,
}

/// The rows above and below the home row sit half a key to its right, so
/// both are a semitone off it and repeat the same pitches, as on Jankó's
/// original keyboard: every note in them can be played from either row.
const ROWS: [RowLayout; 3] = [
    RowLayout {
        keys: &['w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'],
        first_semitones: 1,
        indent_half_keys: 1,
        semitone_row: 1,
    },
    RowLayout {
        keys: &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';'],
        first_semitones: 0,
        indent_half_keys: 0,
        semitone_row: 0,
    },
    RowLayout {
        keys: &['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'],
        first_semitones: 1,
        indent_half_keys: 1,
        semitone_row: 1,
    },
];

const SEMITONES_PER_OCTAVE: i8 = 12;

/// A row of whole tones starting `first` semitones above the home row's first key.
fn whole_tone_row(keys: &[char], first: i8) -> Vec<KeyPosition> {
    keys.iter()
        .zip((first..).step_by(2))
        .map(|(&key, semitones)| KeyPosition { key, semitones })
        .collect()
}

/// The pitch `semitones` above middle 1, spelled with sharps.
fn spell(semitones: i8) -> ReentryPitch {
    use NumberedPitch::*;
    let natural = |degree| (degree, Accidental::Natural);
    let sharp = |degree| (degree, Accidental::Sharp);
    let (degree, accidental) = match semitones.rem_euclid(SEMITONES_PER_OCTAVE) {
        0 => natural(One),
        1 => sharp(One),
        2 => natural(Two),
        3 => sharp(Two),
        4 => natural(Three),
        5 => natural(Four),
        6 => sharp(Four),
        7 => natural(Five),
        8 => sharp(Five),
        9 => natural(Six),
        10 => sharp(Six),
        _ => natural(Seven),
    };
    ReentryPitch {
        degree,
        accidental,
        octave: semitones.div_euclid(SEMITONES_PER_OCTAVE),
    }
}

/// The pitch keys moved by `shift` semitones, clamped to one octave either
/// way. With no shift, the home row's first key (A) types middle 1.
pub fn pitch_keyboard(shift: i8) -> PitchKeyboard {
    let shift = shift.clamp(-SEMITONES_PER_OCTAVE, SEMITONES_PER_OCTAVE);
    let row = |layout: &RowLayout| PitchKeyRow {
        indent_half_keys: layout.indent_half_keys,
        semitone_row: layout.semitone_row,
        keys: whole_tone_row(layout.keys, layout.first_semitones)
            .into_iter()
            .map(|KeyPosition { key, semitones }| PitchKey {
                key,
                pitch: spell(semitones + shift),
            })
            .collect_vec(),
    };
    PitchKeyboard {
        shift,
        rows: ROWS.iter().map(row).collect(),
        can_shift_down: shift > -SEMITONES_PER_OCTAVE,
        can_shift_up: shift < SEMITONES_PER_OCTAVE,
    }
}

#[cfg(test)]
#[path = "pitch_keyboard_tests.rs"]
mod tests;
