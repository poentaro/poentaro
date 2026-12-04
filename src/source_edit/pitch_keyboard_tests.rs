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
        typed(&keyboard, "asdfghjkl;'"),
        "1 2 3 4# 5# 6# 1' 2' 3' 4#' 5#'"
    );
    assert_eq!(
        typed(&keyboard, "qwertyuiop[]"),
        "7, 1# 2# 4 5 6 7 1#' 2#' 4' 5' 6'"
    );
}

#[test]
fn the_bottom_row_repeats_the_top_row_so_a_scale_can_also_dip_down() {
    let keyboard = pitch_keyboard(0);
    assert_eq!(
        typed(&keyboard, "zxcvbnm,./"),
        "1# 2# 4 5 6 7 1#' 2#' 4' 5'"
    );
    assert_eq!(typed(&keyboard, "asdcvbnj"), "1 2 3 4 5 6 7 1'");
    assert_eq!(
        keyboard
            .rows
            .iter()
            .map(|row| row.indent_half_keys)
            .collect_vec(),
        vec![0, 1, 2]
    );
}
#[test]
fn shifting_by_whole_tones_moves_every_pitch_one_key_along_its_row() {
    // One whole tone down puts 1 on S, with the scale in the same shape.
    assert_eq!(typed(&pitch_keyboard(-1), "sdftyuik"), "1 2 3 4 5 6 7 1'");
    assert_eq!(typed(&pitch_keyboard(-1), "a"), "6#,");
    assert_eq!(typed(&pitch_keyboard(1), "a"), "2");
    assert_eq!(typed(&pitch_keyboard(1), "w"), "2#");
}
#[test]
fn shifting_is_clamped_to_an_octave() {
    let up = pitch_keyboard(20);
    assert_eq!(up.shift, 6);
    assert!(!up.can_shift_up && up.can_shift_down);
    assert_eq!(typed(&up, "a"), "1'");
    let down = pitch_keyboard(-20);
    assert_eq!(down.shift, -6);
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
