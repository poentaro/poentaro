//! The names the schema gives General MIDI's sounds, by number.

use crate::{Drum, Sound};

/// The name of General MIDI program `number`, as a config writes it.
pub fn program_name(number: i64) -> Option<&'static str> {
    name_at(&PROGRAMS, number, 0)
}

/// The name of General MIDI percussion key `number`, as a config writes it.
pub fn drum_name(number: i64) -> Option<&'static str> {
    name_at(&DRUMS, number, FIRST_DRUM)
}

/// The General MIDI program `sound` names; `None` for a sung voice or an
/// unset sound.
pub fn program_number(sound: &Sound) -> Option<u8> {
    number_of(&PROGRAMS, &format!("{sound:?}"), 0)
}

/// The General MIDI percussion key `drum` names; `None` when it is unset.
pub fn drum_number(drum: &Drum) -> Option<u8> {
    number_of(&DRUMS, &format!("{drum:?}"), FIRST_DRUM)
}

fn name_at(names: &[&'static str], number: i64, first: u8) -> Option<&'static str> {
    let index = usize::try_from(number - i64::from(first)).ok()?;
    names.get(index).copied()
}

/// The generated variant `AcousticBass` is the schema's `acoustic bass`.
fn number_of(names: &[&str], variant: &str, first: u8) -> Option<u8> {
    let index = names
        .iter()
        .position(|name| name.split(' ').map(capitalised).collect::<String>() == variant)?;
    u8::try_from(index).ok().map(|index| index + first)
}

fn capitalised(word: &str) -> String {
    let mut characters = word.chars();
    characters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(characters)
        .collect()
}

const FIRST_DRUM: u8 = 35;

const PROGRAMS: [&str; 128] = [
    "acoustic grand piano",
    "bright acoustic piano",
    "electric grand piano",
    "honky tonk piano",
    "electric piano one",
    "electric piano two",
    "harpsichord",
    "clavinet",
    "celesta",
    "glockenspiel",
    "music box",
    "vibraphone",
    "marimba",
    "xylophone",
    "tubular bells",
    "dulcimer",
    "drawbar organ",
    "percussive organ",
    "rock organ",
    "church organ",
    "reed organ",
    "accordion",
    "harmonica",
    "tango accordion",
    "acoustic guitar nylon",
    "acoustic guitar steel",
    "electric guitar jazz",
    "electric guitar clean",
    "electric guitar muted",
    "overdriven guitar",
    "distortion guitar",
    "guitar harmonics",
    "acoustic bass",
    "electric bass finger",
    "electric bass pick",
    "fretless bass",
    "slap bass one",
    "slap bass two",
    "synth bass one",
    "synth bass two",
    "violin",
    "viola",
    "cello",
    "contrabass",
    "tremolo strings",
    "pizzicato strings",
    "orchestral harp",
    "timpani",
    "string ensemble one",
    "string ensemble two",
    "synth strings one",
    "synth strings two",
    "choir aahs",
    "voice oohs",
    "synth voice",
    "orchestra hit",
    "trumpet",
    "trombone",
    "tuba",
    "muted trumpet",
    "french horn",
    "brass section",
    "synth brass one",
    "synth brass two",
    "soprano sax",
    "alto sax",
    "tenor sax",
    "baritone sax",
    "oboe",
    "english horn",
    "bassoon",
    "clarinet",
    "piccolo",
    "flute",
    "recorder",
    "pan flute",
    "blown bottle",
    "shakuhachi",
    "whistle",
    "ocarina",
    "square lead",
    "sawtooth lead",
    "calliope lead",
    "chiff lead",
    "charang lead",
    "voice lead",
    "fifths lead",
    "bass and lead",
    "new age pad",
    "warm pad",
    "polysynth pad",
    "choir pad",
    "bowed pad",
    "metallic pad",
    "halo pad",
    "sweep pad",
    "rain effect",
    "soundtrack effect",
    "crystal effect",
    "atmosphere effect",
    "brightness effect",
    "goblins effect",
    "echoes effect",
    "science fiction effect",
    "sitar",
    "banjo",
    "shamisen",
    "koto",
    "kalimba",
    "bagpipe",
    "fiddle",
    "shanai",
    "tinkle bell",
    "agogo",
    "steel drums",
    "woodblock",
    "taiko drum",
    "melodic tom",
    "synth drum",
    "reverse cymbal",
    "guitar fret noise",
    "breath noise",
    "seashore",
    "bird tweet",
    "telephone ring",
    "helicopter",
    "applause",
    "gunshot",
];

const DRUMS: [&str; 47] = [
    "acoustic bass drum",
    "bass drum",
    "side stick",
    "acoustic snare",
    "hand clap",
    "electric snare",
    "low floor tom",
    "closed hi hat",
    "high floor tom",
    "pedal hi hat",
    "low tom",
    "open hi hat",
    "low middle tom",
    "high middle tom",
    "crash cymbal one",
    "high tom",
    "ride cymbal one",
    "chinese cymbal",
    "ride bell",
    "tambourine",
    "splash cymbal",
    "cowbell",
    "crash cymbal two",
    "vibraslap",
    "ride cymbal two",
    "high bongo",
    "low bongo",
    "muted high conga",
    "open high conga",
    "low conga",
    "high timbale",
    "low timbale",
    "high agogo",
    "low agogo",
    "cabasa",
    "maracas",
    "short whistle",
    "long whistle",
    "short guiro",
    "long guiro",
    "claves",
    "high wood block",
    "low wood block",
    "muted cuica",
    "open cuica",
    "muted triangle",
    "open triangle",
];
