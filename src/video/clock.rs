//! Maps the performance's seconds to the video's, which plays a count-in in
//! place of each long rest.

use crate::midi::CountIn;

const COUNT_IN_BEATS: u32 = 4;

/// How long the notes before a count-in ring on into it.
const RELEASE_S: f64 = 0.3;

/// How long the video goes on after the last note.
const ENDING_S: f64 = 1.0;

pub(crate) struct VideoClock {
    /// In order, the first at the very start.
    count_ins: Vec<CountIn>,
    /// Where the performance stops.
    end_s: f64,
}

/// A stretch of the performance between count-ins, and where it plays.
#[derive(Debug, PartialEq)]
pub(crate) struct MusicPiece {
    pub(crate) from_s: f64,
    pub(crate) to_s: f64,
    pub(crate) at_s: f64,
    /// How long it fades out past `to_s`.
    pub(crate) release_s: f64,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Click {
    pub(crate) at_s: f64,
    pub(crate) length_s: f64,
    pub(crate) accented: bool,
}

impl VideoClock {
    pub(crate) fn new(count_ins: Vec<CountIn>, end_s: f64) -> Self {
        VideoClock { count_ins, end_s }
    }

    /// When the performance's `seconds` plays in the video. A time inside a
    /// replaced rest lands proportionally inside its count-in.
    pub(super) fn video_time(&self, seconds: f64) -> f64 {
        self.count_ins
            .iter()
            .map(|count_in| {
                let added = count_in_length_s(count_in);
                let replaced = count_in.to_s - count_in.from_s;
                if seconds >= count_in.to_s {
                    added - replaced
                } else if seconds > count_in.from_s {
                    (seconds - count_in.from_s) * (added / replaced - 1.0)
                } else {
                    0.0
                }
            })
            .sum::<f64>()
            + seconds
    }

    pub(crate) fn duration_s(&self) -> f64 {
        self.video_time(self.end_s) + ENDING_S
    }

    pub(crate) fn music_pieces(&self) -> Vec<MusicPiece> {
        let ends = self
            .count_ins
            .iter()
            .skip(1)
            .map(|next| (next.from_s, RELEASE_S))
            .chain(std::iter::once((self.end_s, ENDING_S)));
        self.count_ins
            .iter()
            .zip(ends)
            .map(|(count_in, (to_s, release_s))| MusicPiece {
                from_s: count_in.to_s,
                to_s,
                at_s: self.video_time(count_in.to_s),
                release_s,
            })
            .collect()
    }

    pub(crate) fn clicks(&self) -> Vec<Click> {
        self.count_ins
            .iter()
            .flat_map(|count_in| {
                let start_s = self.video_time(count_in.to_s) - count_in_length_s(count_in);
                (0..COUNT_IN_BEATS).map(move |beat| Click {
                    at_s: (start_s + f64::from(beat) * count_in.beat_s).max(0.0),
                    length_s: count_in.beat_s,
                    accented: beat == 0,
                })
            })
            .collect()
    }
}

fn count_in_length_s(count_in: &CountIn) -> f64 {
    f64::from(COUNT_IN_BEATS) * count_in.beat_s
}
