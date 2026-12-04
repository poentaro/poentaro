//! The keys that type each pitch during Re-enter Pitches, laid out as a
//! Jankó (isomorphic) keyboard: each key to the right on a row is a whole
//! tone up, and the row above sits a semitone off, so every scale keeps the
//! same shape wherever it starts.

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

/// One row of keys, left to right.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchKeyRow {
    pub keys: Vec<PitchKey>,
}

/// The pitch keys, moved `shift` semitones up (or down), and whether they
/// can move further. Rows run top to bottom; each row is staggered half a
/// key to the right of the row below it, as on a typing keyboard.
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

const TOP_ROW: [char; 9] = ['w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
const HOME_ROW: [char; 10] = ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';'];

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
    let row = |positions: Vec<KeyPosition>| PitchKeyRow {
        keys: positions
            .into_iter()
            .map(|KeyPosition { key, semitones }| PitchKey {
                key,
                pitch: spell(semitones + shift),
            })
            .collect_vec(),
    };
    PitchKeyboard {
        shift,
        rows: vec![
            row(whole_tone_row(&TOP_ROW, 1)),
            row(whole_tone_row(&HOME_ROW, 0)),
        ],
        can_shift_down: shift > -SEMITONES_PER_OCTAVE,
        can_shift_up: shift < SEMITONES_PER_OCTAVE,
    }
}

#[cfg(test)]
#[path = "pitch_keyboard_tests.rs"]
mod tests;
