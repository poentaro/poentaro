use crate::ast::parsed::{Extension, TriadQuality};

use super::spelling::Interval;
use itertools::Itertools;

/// What a chord symbol's triad quality + extension means: which tones it
/// stacks on the root, the suffix to print after the root letter, and the
/// matching chords-db suffix (`None` when chords-db has no voicing for it).
///
/// MIDI playback sounds these tones too (`midi::event_processing::
/// chord_pitch_classes`). Note that `o7` stacks a minor 7th on a diminished
/// triad, i.e. half-diminished `m7b5`.
pub(crate) struct ChordTemplate {
    pub(crate) triad_intervals: [Interval; 3],
    /// The triad plus any added tones, lowest first, each pitch class once.
    pub(crate) intervals: Vec<Interval>,
    pub(crate) name_suffix: String,
    pub(crate) chords_db_suffix: Option<&'static str>,
}

const ROOT: Interval = interval(0, 0);
const MAJOR_SECOND: Interval = interval(1, 2);
const MINOR_THIRD: Interval = interval(2, 3);
const MAJOR_THIRD: Interval = interval(2, 4);
const PERFECT_FOURTH: Interval = interval(3, 5);
const DIMINISHED_FIFTH: Interval = interval(4, 6);
const PERFECT_FIFTH: Interval = interval(4, 7);
const AUGMENTED_FIFTH: Interval = interval(4, 8);
const MAJOR_SIXTH: Interval = interval(5, 9);
const MINOR_SEVENTH: Interval = interval(6, 10);
const MAJOR_SEVENTH: Interval = interval(6, 11);
const MAJOR_NINTH: Interval = interval(8, 14);
const PERFECT_ELEVENTH: Interval = interval(10, 17);

const fn interval(letter_steps: u8, semitones: i8) -> Interval {
    Interval {
        letter_steps,
        semitones,
    }
}

pub(crate) fn chord_template(triad: &TriadQuality, extension: Option<&Extension>) -> ChordTemplate {
    let triad_intervals = match triad {
        TriadQuality::Major => [ROOT, MAJOR_THIRD, PERFECT_FIFTH],
        TriadQuality::Minor => [ROOT, MINOR_THIRD, PERFECT_FIFTH],
        TriadQuality::Diminished => [ROOT, MINOR_THIRD, DIMINISHED_FIFTH],
        TriadQuality::Augmented => [ROOT, MAJOR_THIRD, AUGMENTED_FIFTH],
        TriadQuality::Sus2 => [ROOT, MAJOR_SECOND, PERFECT_FIFTH],
        TriadQuality::Sus4 => [ROOT, PERFECT_FOURTH, PERFECT_FIFTH],
    };
    let added_intervals = extension.map(added_intervals).unwrap_or_default();
    ChordTemplate {
        triad_intervals,
        intervals: triad_intervals
            .iter()
            .chain(added_intervals)
            .copied()
            // `1sus2add9` adds a tone the triad already has.
            .unique_by(|interval| interval.semitones.rem_euclid(12))
            .sorted_by_key(|interval| interval.semitones)
            .collect(),
        name_suffix: name_suffix(triad, extension),
        chords_db_suffix: chords_db_suffix(triad, extension),
    }
}

fn added_intervals(extension: &Extension) -> &'static [Interval] {
    match extension {
        Extension::DominantSeventh => &[MINOR_SEVENTH],
        Extension::MajorSeventh => &[MAJOR_SEVENTH],
        Extension::Sixth => &[MAJOR_SIXTH],
        Extension::SixthNinth => &[MAJOR_SIXTH, MAJOR_NINTH],
        Extension::AddedSecond => &[MAJOR_SECOND],
        Extension::AddedFourth => &[PERFECT_FOURTH],
        Extension::AddedNinth => &[MAJOR_NINTH],
        Extension::AddedEleventh => &[PERFECT_ELEVENTH],
    }
}

fn name_suffix(triad: &TriadQuality, extension: Option<&Extension>) -> String {
    use Extension::{
        AddedEleventh, AddedFourth, AddedNinth, AddedSecond, DominantSeventh, MajorSeventh, Sixth,
        SixthNinth,
    };
    use TriadQuality::{Augmented, Diminished, Major, Minor, Sus2, Sus4};
    let triad_name = match triad {
        Major => "",
        Minor => "m",
        Diminished => "dim",
        Augmented => "aug",
        Sus2 => "sus2",
        Sus4 => "sus4",
    };
    let extension_name = match extension {
        None => "",
        Some(DominantSeventh) => "7",
        Some(MajorSeventh) => "maj7",
        Some(Sixth) => "6",
        Some(SixthNinth) => "6/9",
        Some(AddedSecond) => "add2",
        Some(AddedFourth) => "add4",
        Some(AddedNinth) => "add9",
        Some(AddedEleventh) => "add11",
    };
    match (triad, extension) {
        (Diminished, Some(DominantSeventh)) => "m7b5".to_string(),
        (Diminished, Some(MajorSeventh)) => "dim(maj7)".to_string(),
        (Augmented, Some(MajorSeventh)) => "maj7#5".to_string(),
        (Sus2 | Sus4, Some(DominantSeventh | MajorSeventh | Sixth | SixthNinth)) => {
            format!("{extension_name}{triad_name}")
        }
        _ => format!("{triad_name}{extension_name}"),
    }
}

/// An added 2nd is the added 9th's pitch class, so they share voicings; a
/// diminished triad with a major 6th has the tones of `dim7`.
fn chords_db_suffix(triad: &TriadQuality, extension: Option<&Extension>) -> Option<&'static str> {
    use Extension::{AddedNinth, AddedSecond, DominantSeventh, MajorSeventh, Sixth, SixthNinth};
    use TriadQuality::{Augmented, Diminished, Major, Minor, Sus2, Sus4};
    match (triad, extension) {
        (Major, None) => Some("major"),
        (Minor, None) => Some("minor"),
        (Diminished, None) => Some("dim"),
        (Augmented, None) => Some("aug"),
        (Sus2, None) => Some("sus2"),
        (Sus4, None) => Some("sus4"),
        (Major, Some(DominantSeventh)) => Some("7"),
        (Major, Some(MajorSeventh)) => Some("maj7"),
        (Major, Some(Sixth)) => Some("6"),
        (Major, Some(SixthNinth)) => Some("69"),
        (Major, Some(AddedSecond | AddedNinth)) => Some("add9"),
        (Minor, Some(DominantSeventh)) => Some("m7"),
        (Minor, Some(MajorSeventh)) => Some("mmaj7"),
        (Minor, Some(Sixth)) => Some("m6"),
        (Minor, Some(SixthNinth)) => Some("m69"),
        (Minor, Some(AddedSecond | AddedNinth)) => Some("madd9"),
        (Diminished, Some(DominantSeventh)) => Some("m7b5"),
        (Diminished, Some(Sixth)) => Some("dim7"),
        (Augmented, Some(DominantSeventh)) => Some("aug7"),
        (Augmented, Some(MajorSeventh)) => Some("maj7#5"),
        (Sus4, Some(DominantSeventh)) => Some("7sus4"),
        _ => None,
    }
}
