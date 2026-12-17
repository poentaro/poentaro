//! The soundtrack of a play-along video: the performance with clicks at its
//! count-ins.

use super::{
    encode_wav, init_synth, normalize_peak, render_samples, render_score_to_samples, MidiEvent,
    GM_PERCUSSION_CHANNEL, GM_STANDARD_KIT_PROGRAM, SAMPLE_RATE, TARGET_PEAK,
};
use crate::error::IrrecoverableError;
use crate::midi::metronome::{ACCENT_KEY, BEAT_KEY};
use crate::video::{MusicPiece, VideoClock};

/// How loud a click peaks next to the music's [`TARGET_PEAK`].
const CLICK_PEAK: f32 = 0.35;

/// Hides the jump where the music picks up mid-sound, too short to dull the
/// first note.
const FADE_IN_SAMPLES: usize = SAMPLE_RATE as usize / 200; // 5 ms

struct StereoSamples {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl StereoSamples {
    /// Adds `source` from its sample `from`, scaled by `gain` of the index
    /// into the copy, at `at`, for `length` samples or until either ends.
    fn mix(
        &mut self,
        source: &StereoSamples,
        from: usize,
        at: usize,
        length: usize,
        gain: impl Fn(usize) -> f32,
    ) {
        for (target, source) in [
            (&mut self.left, &source.left),
            (&mut self.right, &source.right),
        ] {
            target
                .iter_mut()
                .skip(at)
                .zip(source.iter().skip(from).take(length))
                .enumerate()
                .for_each(|(index, (target, sample))| *target += sample * gain(index));
        }
    }
}

/// Synthesize `midi_bytes` (the whole performance) as `clock` plays it, with
/// `vocals` mixed in as [`super::write_wav`] does.
pub(crate) fn write_counted_in_wav(
    midi_bytes: &[u8],
    sf2_bytes: &[u8],
    vocals: &[f32],
    clock: &VideoClock,
) -> Result<Vec<u8>, IrrecoverableError> {
    let (left, right) = render_score_to_samples(midi_bytes, sf2_bytes, None, vocals)?;
    let music = StereoSamples { left, right };
    let length = samples(clock.duration_s());
    let mut output = StereoSamples {
        left: vec![0.0; length],
        right: vec![0.0; length],
    };
    for piece in clock.music_pieces() {
        mix_piece(&mut output, &music, &piece);
    }

    let accent = click(sf2_bytes, ACCENT_KEY)?;
    let beat = click(sf2_bytes, BEAT_KEY)?;
    for count_in in clock.clicks() {
        let sound = if count_in.accented { &accent } else { &beat };
        let length = samples(count_in.length_s);
        output.mix(sound, 0, samples(count_in.at_s), length, |_| {
            CLICK_PEAK / TARGET_PEAK
        });
    }
    encode_wav(&output.left, &output.right)
}

/// The piece's last notes ring on into what follows, fading out.
fn mix_piece(output: &mut StereoSamples, music: &StereoSamples, piece: &MusicPiece) {
    let from = samples(piece.from_s);
    let body = samples(piece.to_s).saturating_sub(from);
    let release = samples(piece.release_s);
    output.mix(music, from, samples(piece.at_s), body + release, |index| {
        let fade_in = if from == 0 {
            1.0
        } else {
            (index as f32 / FADE_IN_SAMPLES as f32).min(1.0)
        };
        let fade_out = if index < body {
            1.0
        } else {
            1.0 - (index - body) as f32 / release as f32
        };
        fade_in * fade_out
    });
}

/// One second of the metronome's `key`, peaking at [`TARGET_PEAK`].
fn click(sf2_bytes: &[u8], key: u8) -> Result<StereoSamples, IrrecoverableError> {
    let mut synth = init_synth(sf2_bytes)?;
    let mut click = StereoSamples {
        left: Vec::new(),
        right: Vec::new(),
    };
    for event in [
        MidiEvent::ProgramChange {
            channel: GM_PERCUSSION_CHANNEL,
            program_id: GM_STANDARD_KIT_PROGRAM,
        },
        MidiEvent::NoteOn {
            channel: GM_PERCUSSION_CHANNEL,
            key,
            vel: 100,
        },
    ] {
        synth.send_event(event).ok();
    }
    render_samples(
        &mut synth,
        SAMPLE_RATE as usize,
        &mut click.left,
        &mut click.right,
    );
    normalize_peak(&mut click.left, &mut click.right);
    Ok(click)
}

fn samples(seconds: f64) -> usize {
    (seconds * f64::from(SAMPLE_RATE)).round() as usize
}
