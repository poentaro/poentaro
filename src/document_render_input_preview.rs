use super::{render_documents, DocumentOrder, RenderView};
use crate::{ast::grouped::Score, error::IrrecoverableError, grid_layout::PageLayout};

pub(super) struct InputPreview {
    first_measure: usize,
    engrave_rests: bool,
}

pub(super) struct RhythmCursor<'a> {
    pub(super) timeline: &'a crate::midi::PlaybackTimeline,
    pub(super) latest_onset: &'a mut Option<crate::note_spans::NoteSourceSpan>,
    pub(super) timings: &'a mut Vec<crate::midi::NoteTiming>,
}

impl InputPreview {
    pub(super) fn compile(&self, score: &Score) -> crate::compiler::CompileResult {
        let mut result = if self.engrave_rests {
            crate::compiler::compile_for_pitch_input(score)
        } else {
            crate::compiler::compile(score)
        };
        // Keep layout and note identities local to the cropped score.
        for decoration in result
            .blocks
            .iter_mut()
            .flat_map(|block| &mut block.decorations)
        {
            if let crate::compiler::Decoration::DirectiveLine {
                bar_number: Some(number),
                ..
            } = decoration
            {
                *number += self.first_measure as u32;
            }
        }
        result
    }
}

pub(crate) fn render_rhythm_preview(
    score: &mut Score,
    first_measure: usize,
    timeline: &crate::midi::PlaybackTimeline,
    latest_onset: &mut Option<crate::note_spans::NoteSourceSpan>,
) -> Result<
    (
        Vec<crate::renderer::new_types::SvgDocument>,
        Vec<crate::midi::NoteTiming>,
    ),
    IrrecoverableError,
> {
    let mut timings = Vec::new();
    let cursor = RhythmCursor {
        timeline,
        latest_onset,
        timings: &mut timings,
    };
    let settings = InputPreview {
        first_measure,
        engrave_rests: false,
    };
    let documents = render_input_preview(score, DocumentOrder::Rhythm(settings, cursor))?;
    Ok((documents, timings))
}

/// The width the input dialogs' previews are engraved at. The web shows them
/// no larger than this, so a wide dialog fits more measures instead of
/// blowing the notes up.
const INPUT_PREVIEW_WIDTH_PT: f32 = 440.0;

fn render_input_preview(
    score: &mut Score,
    order: DocumentOrder<'_>,
) -> Result<Vec<crate::renderer::new_types::SvgDocument>, IrrecoverableError> {
    score.metadata.title = None;
    score.metadata.subtitle = None;
    score.metadata.author = None;
    let view = RenderView {
        page_layout: PageLayout::Continuous(crate::grid_layout::ContinuousPage {
            width_pt: INPUT_PREVIEW_WIDTH_PT,
            cuts: crate::grid_layout::SheetCuts::PerSystem,
        }),
        ..RenderView::default()
    };
    render_documents(score, &[], None, view, order).map(|result| result.documents)
}

/// The pitch-entry engraving, and its notes' spans keyed to its note IDs.
pub struct PitchInputRender {
    pub documents: Vec<crate::renderer::new_types::SvgDocument>,
    pub spans: crate::NoteSpansResult,
}

/// Engrave the selected part and measures, keeping individual rests available
/// as pitch targets.
pub fn render_pitch_input(
    source: &str,
    part: &str,
    start: usize,
    end: usize,
) -> Option<PitchInputRender> {
    let score = crate::compile(source, "pitch-preview.poentaro", &[]).ok()?;
    let mut range = crate::midi::build_measure_range_score(&score, start, end)?;
    let first_measure = start.min(end).min(score.measures.len().saturating_sub(1));
    crate::apply_track_filter(&mut range, Some(&[part.to_owned()]));
    let settings = InputPreview {
        first_measure,
        engrave_rests: true,
    };
    Some(PitchInputRender {
        documents: render_input_preview(&mut range, DocumentOrder::Input(settings)).ok()?,
        spans: crate::note_spans::collect_note_spans(&range, false),
    })
}
