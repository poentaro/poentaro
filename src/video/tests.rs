use super::frame_rate::{lowest_frame_rate, MAX_FRAMES_PER_SECOND};
use super::*;
use crate::midi::CountIn;

static SF2_BYTES: &[u8] = include_bytes!("../../fonts/GeneralUser_GS.sf2");

/// The Tenor and its words, shared with a Bass: two resting measures, then
/// sixteen sung ones; 4/4 at 240 bpm, so a measure lasts 1 s.
fn source() -> String {
    let sung = "\n    [T] 1 2 3 4\n    [B] 1, 2, 3, 4,\n    [w] 我們道途\n".repeat(16);
    format!(
        r#"metadata {{ title "t", author "a", merge duplicate measures across parts: no }},

parts ["Violin" [V]: notes, "Tenor" [T]: notes, "Bass" [B]: notes, "Lyrics" [w]: lyrics [T, B]],

score """
    time=4/4 key=C4 bpm=240
    [V] 1 1 1 1

    [V] 1 1 1 1
{sung}    """,
"#
    )
}

fn video_showing(source: &str, tracks: &[&str]) -> ScoreVideo {
    video_of(source, tracks, None, VideoShape::Portrait)
}

fn video_of(
    source: &str,
    tracks: &[&str],
    sounding: Option<&[&str]>,
    shape: VideoShape,
) -> ScoreVideo {
    let names = |tracks: &[&str]| tracks.iter().map(ToString::to_string).collect();
    export_video(&VideoExport {
        source,
        filename: "test.poentaro",
        visibility: &ResolvedPartVisibility {
            rendered_tracks: Some(names(tracks)),
            sounding_tracks: sounding.map(names),
            ..ResolvedPartVisibility::default()
        },
        shape,
        note_labels: NoteLabels::Degrees,
        instruments: &[],
        sf2_bytes: SF2_BYTES,
        vocals: &[],
        excerpt: None,
    })
    .unwrap()
}

#[test]
fn a_replaced_rest_shifts_everything_after_it() {
    let clock = VideoClock::new(
        vec![
            CountIn {
                from_s: 0.0,
                to_s: 10.0,
                beat_s: 0.5,
            },
            CountIn {
                from_s: 20.0,
                to_s: 40.0,
                beat_s: 1.0,
            },
        ],
        50.0,
    );
    let times = [0.0, 5.0, 10.0, 20.0, 30.0, 40.0, 50.0].map(|time| clock.video_time(time));
    assert_eq!(times, [0.0, 1.0, 2.0, 12.0, 14.0, 16.0, 26.0]);
    assert_eq!(clock.duration_s(), 27.0);
    let clicks = clock.clicks().iter().map(|click| click.at_s).collect_vec();
    assert_eq!(clicks, [0.0, 0.5, 1.0, 1.5, 12.0, 13.0, 14.0, 15.0]);
    let pieces = clock.music_pieces();
    let at = pieces
        .iter()
        .map(|piece| [piece.from_s, piece.to_s, piece.at_s])
        .collect_vec();
    assert_eq!(at, [[10.0, 20.0, 2.0], [40.0, 50.0, 16.0]]);
}

#[test]
fn the_soundtrack_lasts_as_long_as_the_video() {
    let video = video_showing(&source(), &["T", "w"]);
    // Four clicks (1 s), sixteen measures and the ending.
    assert!((video.duration_s - 18.0).abs() < 1e-3);
    let samples = hound::WavReader::new(std::io::Cursor::new(&video.wav))
        .unwrap()
        .duration();
    let seconds = f64::from(samples) / f64::from(crate::wav::SAMPLE_RATE);
    assert!((seconds - video.duration_s).abs() < 1e-3);
}

#[test]
fn syllables_light_up_with_the_shown_singer() {
    for singer in ["T", "B"] {
        let alone = video_showing(&source(), &[singer]).cursor_spans.len();
        let with_words = video_showing(&source(), &[singer, "w"]).cursor_spans.len();
        assert_eq!(with_words - alone, 16 * 4, "{singer}");
    }
}

#[test]
fn the_line_being_played_is_always_in_the_frame() {
    for shape in [VideoShape::Portrait, VideoShape::Landscape] {
        let video = video_of(&source(), &["V", "T", "B", "w"], None, shape);
        let frame_height = video.frame_height_px as f32 / video.scale;
        assert!(!video.page_jumps.is_empty());
        for span in &video.cursor_spans {
            let y = video
                .page_jumps
                .iter()
                .take_while(|jump| jump.at_s <= span.start_s)
                .last()
                .map_or(0.0, |jump| jump.y);
            assert!(span.y >= y && span.y + span.height <= y + frame_height + 0.5);
        }
    }
}

#[test]
fn the_frame_rate_is_the_lowest_that_lands_on_every_note() {
    let video = video_showing(&source(), &["T", "w"]);
    // Four quarter notes a second.
    assert!((video.frames_per_second - 4.0).abs() < 1e-3);
    let eighths = source().replace("1 2 3 4", "1_ 1_ 2 3 4");
    let video = video_showing(&eighths, &["T"]);
    assert!((video.frames_per_second - 8.0).abs() < 1e-3);
}

#[test]
fn a_frame_rate_need_not_be_a_whole_number() {
    let beat_s = 60.0 / 100.0;
    let times = (0..50)
        .map(|eighth| f64::from(eighth) * beat_s / 2.0)
        .collect_vec();
    let rate = lowest_frame_rate(&times, &[beat_s]);
    assert!((rate - 10.0 / 3.0).abs() < 1e-9);
}

#[test]
fn notes_no_low_rate_lands_on_get_the_highest_one() {
    // Slowing down throughout.
    let times = (0..40)
        .map(|note| 0.4 * f64::from(note).powf(1.13))
        .collect_vec();
    assert_eq!(lowest_frame_rate(&times, &[0.4]), MAX_FRAMES_PER_SECOND);
}

#[test]
fn a_tall_score_is_drawn_smaller_to_fit_a_line_in_the_frame() {
    let names = (0..30).map(|n| format!("P{n}")).collect_vec();
    let parts = names
        .iter()
        .map(|n| format!("\"{n}\" [{n}]: notes"))
        .join(", ");
    let lines = names
        .iter()
        .enumerate()
        .map(|(i, n)| format!("    [{n}] {} 2 3 4\n", i % 7 + 1))
        .join("");
    let source = format!(
        "metadata {{ title \"t\", author \"a\", merge duplicate measures across parts: no }},\n\nparts [{parts}],\n\nscore \"\"\"\n    time=4/4 key=C4 bpm=240\n{lines}    \"\"\",\n"
    );
    let video = video_showing(&source, &names.iter().map(String::as_str).collect_vec());
    let frame_height = video.frame_height_px as f32 / video.scale;
    assert!(video.scale < 3.0);
    assert!(PageLines::of(&video.page).tallest_pt() <= frame_height);
}

#[test]
fn only_the_sounding_parts_are_heard() {
    // The Violin has rested by the time the count-in ends, a second in.
    let video = video_of(&source(), &["T", "w"], Some(&["V"]), VideoShape::Portrait);
    let loudest = hound::WavReader::new(std::io::Cursor::new(&video.wav))
        .unwrap()
        .samples::<i16>()
        .skip(4 * crate::wav::SAMPLE_RATE as usize)
        .map(|sample| sample.unwrap().unsigned_abs())
        .max();
    assert!(loudest.unwrap() < 300, "{loudest:?}");
}
