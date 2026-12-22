//! Real body for the video export `Guest` method `guest_impl.rs` dispatches
//! to. Kept at the exact by-value parameter types the `Guest` trait requires
//! (see `mod.rs`'s doc comment), so `needless_pass_by_value` is relaxed here.
#![allow(clippy::needless_pass_by_value)]

use super::*;
use poentaro::video::{export_video, VideoExport};

pub(super) fn generate_video(
    source: String,
    visibility: ResolvedPartVisibility,
    shape: VideoShape,
    raw_instruments: Vec<InstrumentInfo>,
    note_labels: NoteLabels,
    soundfont: Vec<u8>,
    vocals: Vec<f32>,
    excerpt: Option<ExportExcerpt>,
) -> GenerateVideoResponse {
    let excerpt = excerpt.map(super::guest_generate_and_timings::export_excerpt_from_wit);
    let instruments: Vec<poentaro::parser::parts_parser::InstrumentInfo> = raw_instruments
        .into_iter()
        .map(instrument_info_from_wit)
        .collect();
    if let Err(diagnostics) = crate::opened_document::open_checked(&source, &instruments) {
        return GenerateVideoResponse::Err(diagnostics_error_to_wit(&diagnostics));
    }
    match export_video(&VideoExport {
        source: &source,
        filename: "input.poentaro",
        visibility: &resolved_part_visibility_from_wit(visibility),
        shape: match shape {
            VideoShape::Portrait => poentaro::video::VideoShape::Portrait,
            VideoShape::Landscape => poentaro::video::VideoShape::Landscape,
        },
        note_labels: note_labels_from_wit(note_labels),
        instruments: &instruments,
        sf2_bytes: &soundfont,
        vocals: &vocals,
        excerpt: excerpt.as_ref(),
    }) {
        Ok(video) => GenerateVideoResponse::Ok(score_video_to_wit(video)),
        Err(error) => GenerateVideoResponse::Err(diagnostics_error_to_wit(&[
            crate::diagnostics::diagnostic_from_error(&error),
        ])),
    }
}

fn score_video_to_wit(video: poentaro::video::ScoreVideo) -> ScoreVideo {
    ScoreVideo {
        page: svg_document_to_wit(&crate::svg_types_convert::svg_document_to_out(&video.page)),
        wav: video.wav,
        duration_s: video.duration_s,
        frames_per_second: video.frames_per_second,
        frame_width_px: video.frame_width_px,
        frame_height_px: video.frame_height_px,
        scale: video.scale,
        cursor_spans: video
            .cursor_spans
            .into_iter()
            .map(|span| VideoCursorSpan {
                start_s: span.start_s,
                end_s: span.end_s,
                x: span.x,
                y: span.y,
                width: span.width,
                height: span.height,
            })
            .collect(),
        page_jumps: video
            .page_jumps
            .into_iter()
            .map(|jump| VideoPageJump {
                at_s: jump.at_s,
                y: jump.y,
            })
            .collect(),
    }
}
