//! The four strings of a bass in standard tuning.

/// One string, highest first: the order the bass tab view stacks them in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BassString {
    G,
    D,
    A,
    E,
}

impl BassString {
    pub(crate) const ALL: [Self; 4] = [Self::G, Self::D, Self::A, Self::E];

    /// The open string's pitch as a MIDI note number.
    pub(super) fn open_midi(self) -> i32 {
        match self {
            Self::G => 43,
            Self::D => 38,
            Self::A => 33,
            Self::E => 28,
        }
    }

    /// How many strings are drawn above this one.
    pub(crate) fn strings_above(self) -> usize {
        self as usize
    }
}
