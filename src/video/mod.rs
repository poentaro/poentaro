//! A play-along video of a score: the shown parts on one tall
//! page that jumps line by line, with the playback cursor and a
//! soundtrack. This module decides everything a frame shows and when; the
//! web app draws the page and encodes the frames.

mod clock;
mod frame_rate;
mod scene;

pub(crate) use clock::{MusicPiece, VideoClock};
pub use scene::{CursorSpan, PageJump};

use itertools::Itertools;

use crate::error::{IrrecoverableError, IrrecoverableErrorKind, Span};
use crate::grid_layout::{ContinuousPage, PageLayout, SheetCuts};
use crate::parser::parts_parser::InstrumentInfo;
use crate::renderer::new_types::SvgDocument;
use crate::{NoteLabels, RenderView, ResolvedPartVisibility, ScoreOrder};
use scene::PageLines;

/// The frame's shape, full HD either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoShape {
    /// 9:16, as a phone is held.
    Portrait,
    /// 16:9, as a television or a phone on its side.
    Landscape,
}

impl VideoShape {
    pub fn width_px(self) -> u32 {
        match self {
            VideoShape::Portrait => 1080,
            VideoShape::Landscape => 1920,
        }
    }

    pub fn height_px(self) -> u32 {
        match self {
            VideoShape::Portrait => 1920,
            VideoShape::Landscape => 1080,
        }
    }

    /// The page width a frame shows, so notes are the size a phone shows them.
    fn page_width_pt(self) -> f32 {
        self.width_px() as f32 / PHONE_PX_PER_PT
    }

    fn frame_height_pt(self, page_width_pt: f32) -> f32 {
        page_width_pt * self.height_px() as f32 / self.width_px() as f32
    }
}

const PHONE_PX_PER_PT: f32 = 3.0;

/// The most of a frame's height one line may take. A score with more parts
/// than that is drawn smaller.
const MAX_LINE_SHARE: f32 = 0.9;

pub struct VideoExport<'a> {
    pub source: &'a str,
    pub filename: &'a str,
    /// What is drawn, and what sounds.
    pub visibility: &'a ResolvedPartVisibility,
    pub shape: VideoShape,
    pub note_labels: NoteLabels,
    pub instruments: &'a [InstrumentInfo],
    pub sf2_bytes: &'a [u8],
    /// Mono samples from `poentaro_singer::sing` of the
    /// [`crate::singing_plan_from_source_filtered`] of the parts that sound; empty
    /// when nothing sings.
    pub vocals: &'a [f32],
    /// Only these measures, with a count-in of their own, when given.
    pub excerpt: Option<&'a crate::excerpt::MeasureRangeSelection>,
}

pub struct ScoreVideo {
    pub page: SvgDocument,
    pub wav: Vec<u8>,
    pub frame_width_px: u32,
    pub frame_height_px: u32,
    pub duration_s: f64,
    /// Steady, and as low as the score allows. Changes may be slightly off a
    /// frame, so frame `n` shows the moment halfway through it.
    pub frames_per_second: f64,
    /// Frame pixels per page point.
    pub scale: f32,
    /// What lights up on the page, and when.
    pub cursor_spans: Vec<CursorSpan>,
    /// Where the page jumps to, in order. It starts at the top.
    pub page_jumps: Vec<PageJump>,
}

pub fn export_video(export: &VideoExport) -> Result<ScoreVideo, IrrecoverableError> {
    let score = crate::excerpt::cut(
        crate::compile(export.source, export.filename, export.instruments)?,
        export.excerpt,
    )?;
    let timeline = crate::midi::practice_timeline(
        &score,
        export.visibility.rendered_tracks.as_deref(),
        export.visibility.sounding_tracks.as_deref(),
    )?;
    let beats_s = timeline
        .count_ins
        .iter()
        .map(|count_in| count_in.beat_s)
        .collect_vec();
    let clock = VideoClock::new(timeline.count_ins, timeline.end_s);
    let midi = crate::midi::write_midi(&crate::audio_source::instruments_only(timeline.heard))?;
    let wav = crate::wav::write_counted_in_wav(&midi, export.sf2_bytes, export.vocals, &clock)?;

    let page = fitted_page(export)?;
    let frame_height_pt = export.shape.frame_height_pt(page.width_pt);
    let scene = scene::scene(&page, &timeline.note_timings, &clock, frame_height_pt);
    let change_times_s = scene
        .cursor_spans
        .iter()
        .flat_map(|span| [span.start_s, span.end_s])
        .collect_vec();
    Ok(ScoreVideo {
        frames_per_second: frame_rate::lowest_frame_rate(&change_times_s, &beats_s),
        scale: export.shape.width_px() as f32 / page.width_pt,
        page,
        wav,
        frame_width_px: export.shape.width_px(),
        frame_height_px: export.shape.height_px(),
        duration_s: clock.duration_s(),
        cursor_spans: scene.cursor_spans,
        page_jumps: scene.page_jumps,
    })
}

/// The page at phone width, or wide enough for its tallest line to fit in a
/// frame.
fn fitted_page(export: &VideoExport) -> Result<SvgDocument, IrrecoverableError> {
    let page = page_of_width(export, export.shape.page_width_pt())?;
    let tallest = PageLines::of(&page).tallest_pt();
    let most = export.shape.frame_height_pt(page.width_pt) * MAX_LINE_SHARE;
    if tallest <= most {
        return Ok(page);
    }
    page_of_width(export, page.width_pt * tallest / most)
}

fn page_of_width(export: &VideoExport, width_pt: f32) -> Result<SvgDocument, IrrecoverableError> {
    crate::render_excerpt_from_source(
        export.source,
        export.filename,
        crate::excerpt::ExportScope {
            visibility: export.visibility,
            excerpt: export.excerpt,
        },
        export.instruments,
        RenderView {
            note_labels: export.note_labels,
            page_layout: PageLayout::Continuous(ContinuousPage {
                width_pt,
                cuts: SheetCuts::Uncut,
            }),
            score_order: ScoreOrder::Expanded,
        },
    )?
    .documents
    .into_iter()
    .next()
    .ok_or_else(|| {
        IrrecoverableError::new(IrrecoverableErrorKind::internal_invariant(
            Span::new(0, 0),
            "internal invariant: an uncut continuous layout has one page",
        ))
    })
}

#[cfg(test)]
mod tests;
