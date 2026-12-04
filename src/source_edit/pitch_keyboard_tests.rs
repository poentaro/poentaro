use super::*;
use NumberedPitch::*;

fn typed(keyboard: &PitchKeyboard, keys: &str) -> String {
    keys.chars()
        .map(|key| {
            let pitch = keyboard
                .rows
                .iter()
                .flat_map(|row| &row.keys)
                .find(|binding| binding.key == key)
                .map(|binding| &binding.pitch)
                .unwrap_or_else(|| panic!("no key {key}"));
            let sharp = if pitch.accidental == Accidental::Sharp {
                "#"
            } else {
                ""
            };
            let marker = if pitch.octave < 0 { "," } else { "'" };
            format!(
                "{}{sharp}{}",
                pitch.degree.to_digit(),
                marker.repeat(pitch.octave.unsigned_abs() as usize)
            )
        })
        .join(" ")
}

#[test]
fn a_major_scale_steps_up_to_the_top_row_and_back() {
    assert_eq!(typed(&pitch_keyboard(0), "asdrtyuj"), "1 2 3 4 5 6 7 1'");
}

#[test]
fn the_home_row_is_whole_tones_and_the_top_row_sits_a_semitone_up() {
    let keyboard = pitch_keyboard(0);
    assert_eq!(
        typed(&keyboard, "asdfghjkl;"),
        "1 2 3 4# 5# 6# 1' 2' 3' 4#'"
    );
    assert_eq!(typed(&keyboard, "wertyuiop"), "1# 2# 4 5 6 7 1#' 2#' 4'");
}

#[test]
fn shifting_the_keyboard_keeps_the_scale_shape() {
    // Starting the same shape on S gives the major scale a whole tone up.
    assert_eq!(typed(&pitch_keyboard(-2), "sdftyuik"), "1 2 3 4 5 6 7 1'");
    assert_eq!(typed(&pitch_keyboard(-1), "a"), "7,");
    assert_eq!(typed(&pitch_keyboard(1), "a"), "1#");
}

#[test]
fn shifting_is_clamped_to_an_octave() {
    let up = pitch_keyboard(20);
    assert_eq!(up.shift, 12);
    assert!(!up.can_shift_up && up.can_shift_down);
    assert_eq!(typed(&up, "a"), "1'");
    let down = pitch_keyboard(-20);
    assert_eq!(down.shift, -12);
    assert!(down.can_shift_up && !down.can_shift_down);
    assert_eq!(
        down.rows[1].keys[0].pitch,
        ReentryPitch {
            degree: One,
            accidental: Accidental::Natural,
            octave: -1,
        }
    );
}
