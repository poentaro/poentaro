#[path = "document_render_order.rs"]
mod order;
use order::ExpandedScore;
pub use order::ScoreOrder;

use crate::ast::grouped::Score;
use crate::compiler::NoteLabels;
use crate::error::IrrecoverableError;
use crate::filters::ResolvedPartVisibility;
use crate::grid_layout::{MeasureRange, PageLayout};
use crate::part_info::PartInfo;
use std::ops::RangeInclusive;

/// Output of a successful render: typed SVG document tree and any diagnostics.
#[derive(Debug)]
pub struct RenderDocumentOutput {
    /// One typed SVG document per page.
    pub documents: Vec<crate::renderer::new_types::SvgDocument>,
    /// Diagnostics collected during grouping (e.g. lyrics underflow).
    pub diagnostics: Vec<crate::error::Diagnostic>,
}

/// Typed SVG document trees plus any diagnostics found during layout (e.g.
/// `WarningKind::MeasureOverflow`) — merged by callers on top of
/// `collect_measure_diagnostics`'s pre-layout, grouped-`Score` diagnostics.
struct DocumentsResult {
    documents: Vec<crate::renderer::new_types::SvgDocument>,
    diagnostics: Vec<crate::error::Diagnostic>,
}

struct InputPreview {
    first_measure: usize,
    engrave_rests: bool,
}

impl InputPreview {
    fn compile(self, score: &Score) -> crate::compiler::CompileResult {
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

fn compile_document(
    score: &Score,
    expanded: Option<&ExpandedScore>,
    input_preview: Option<InputPreview>,
) -> crate::compiler::CompileResult {
    match (input_preview, expanded) {
        (Some(preview), _) => preview.compile(score),
        (None, Some(expanded)) => {
            crate::compiler::compile_expanded(score, &expanded.score, &expanded.origins)
        }
        (None, None) => crate::compiler::compile(score),
    }
}

/// Lays `score` out on `page_layout` and renders each page, with
/// `highlighted_measure_ranges` (disjoint, inclusive) highlighted.
fn render_documents(
    score: &Score,
    parts: &[PartInfo],
    highlighted_measure_ranges: Option<Vec<MeasureRange>>,
    view: RenderView,
    expanded: Option<&ExpandedScore>,
    input_preview: Option<InputPreview>,
) -> Result<DocumentsResult, IrrecoverableError> {
    let compile_result = compile_document(score, expanded, input_preview);
    let RenderView {
        note_labels,
        page_layout,
        ..
    } = view;
    let written_score = score;
    let score = expanded.map_or(score, |expanded| &expanded.score);
    let mut config = crate::render_config::RenderConfig::from_metadata(&score.metadata);
    config.page_margin_pt = page_layout.margin_pt(config.page_margin_pt);
    let header = crate::build_header(score, parts);
    let compile_result = crate::compiler::label_note_heads_with_parts(
        compile_result,
        score,
        written_score,
        note_labels,
    );
    let compile_result = crate::consolidator::consolidate(compile_result);
    let crate::grid_layout::LayoutOutput {
        pages: mut grid_pages,
        diagnostics,
    } = crate::grid_layout::layout(
        &compile_result,
        &config,
        &header,
        page_layout,
        highlighted_measure_ranges,
    );
    if let Some(expanded) = expanded {
        for target in grid_pages
            .iter_mut()
            .flat_map(|page| &mut page.playback_cursor_targets)
        {
            target.sequence_entry_index = expanded
                .origins
                .get(target.measure_index)
                .and_then(|origin| origin.sequence_entry_index);
        }
    }
    let abs = crate::coordinate_resolver::resolve(
        &grid_pages,
        config.note_number_width as f32,
        config.page_frame(),
        crate::coordinate_resolver::ResolveFontSizes {
            lyric: config.lyric_font_sizes(),
            notes: config.notes_font_size(),
            chords: config.chords_font_size(),
            labels: crate::coordinate_resolver::LabelFontSizes {
                measure_number: config.measure_number_font_size as f32,
                section_label: config.section_label_font_size as f32,
                section_label_vertical_padding_pt: config.section_label_vertical_padding_pt(),
                part_label: config.part_label_font_size as f32,
                measure_number_bold: config.measure_number_bold,
                measure_number_italic: config.measure_number_italic,
                measure_number_underline: config.measure_number_underline,
                measure_number_font_family: config.measure_number_font_family,
                section_label_bold: config.section_label_bold,
                section_label_italic: config.section_label_italic,
                section_label_underline: config.section_label_underline,
                section_label_font_family: config.section_label_font_family,
                part_label_bold: config.part_label_bold,
                part_label_italic: config.part_label_italic,
                part_label_underline: config.part_label_underline,
                part_label_font_family: config.part_label_font_family,
                sequence_bold: config.sequence_bold,
                sequence_italic: config.sequence_italic,
                sequence_underline: config.sequence_underline,
                sequence_font_family: config.sequence_font_family,
            },
            paddings: config.element_paddings(),
            page_number_vertical_padding_pt: config.page_number_vertical_padding_pt(),
            glyph_font_families: config.glyph_font_families,
        },
    )?;
    Ok(DocumentsResult {
        documents: crate::renderer::new_renderer::render_new(&abs, &config),
        diagnostics,
    })
}

#[cfg(feature = "midi")]
pub(crate) fn render_rhythm_preview(
    score: &mut Score,
    first_measure: usize,
) -> Result<Vec<crate::renderer::new_types::SvgDocument>, IrrecoverableError> {
    render_input_preview(score, first_measure, false)
}

#[cfg(feature = "midi")]
fn render_input_preview(
    score: &mut Score,
    first_measure: usize,
    engrave_rests: bool,
) -> Result<Vec<crate::renderer::new_types::SvgDocument>, IrrecoverableError> {
    score.metadata.title = None;
    score.metadata.subtitle = None;
    score.metadata.author = None;
    let view = RenderView {
        page_layout: PageLayout::Continuous(crate::grid_layout::ContinuousPage { width_pt: 275.0 }),
        ..RenderView::default()
    };
    render_documents(
        score,
        &[],
        None,
        view,
        None,
        Some(InputPreview {
            first_measure,
            engrave_rests,
        }),
    )
    .map(|result| result.documents)
}

/// The pitch-entry engraving, and its notes' spans keyed to its note IDs.
pub struct PitchInputRender {
    pub documents: Vec<crate::renderer::new_types::SvgDocument>,
    pub spans: crate::NoteSpansResult,
}

/// Engrave the selected part and measures, keeping individual rests available
/// as pitch targets.
#[cfg(feature = "midi")]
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
    Some(PitchInputRender {
        documents: render_input_preview(&mut range, first_measure, true).ok()?,
        spans: crate::note_spans::collect_note_spans(&range, false),
    })
}

#[cfg(feature = "pdf")]
pub(crate) fn render_pdf_pages(
    score: &Score,
    parts: &[PartInfo],
    view: RenderView,
) -> Result<Vec<String>, IrrecoverableError> {
    let expanded = view.score_order.expand(score)?;
    let result = render_documents(score, parts, None, view, expanded.as_ref(), None)?;
    Ok(crate::serializer::serialize(&result.documents, None))
}

/// How the preview draws a score: what its note heads read and the pages it
/// lands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderView {
    pub note_labels: NoteLabels,
    pub page_layout: PageLayout,
    pub score_order: ScoreOrder,
}

impl Default for RenderView {
    /// Scale degrees on A4 pages, as the score prints.
    fn default() -> Self {
        RenderView {
            note_labels: NoteLabels::default(),
            page_layout: PageLayout::A4,
            score_order: ScoreOrder::Written,
        }
    }
}

/// Parse, group, apply a resolved part visibility, and return typed SVG document trees.
///
/// Parts outside `visibility.rendered_tracks` are not rendered; a lyric part
/// shown while its target is hidden still draws against the target's columns.
pub fn render_documents_from_source_with_visibility(
    source: &str,
    filename: &str,
    visibility: &ResolvedPartVisibility,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    view: RenderView,
) -> Result<RenderDocumentOutput, IrrecoverableError> {
    render_documents_from_source(source, filename, None, visibility, instruments, view)
}

/// Which measures the preview highlights in each score order.
pub struct MeasureHighlight<'a> {
    pub written_ranges: &'a [MeasureRange],
    pub sequence_entries: Option<RangeInclusive<usize>>,
}

/// Like [`render_documents_from_source_with_visibility`], with measure
/// highlights. Expanded order can highlight specific sequence occurrences.
pub fn render_documents_with_highlight_range_and_visibility(
    source: &str,
    filename: &str,
    highlight: MeasureHighlight<'_>,
    visibility: &ResolvedPartVisibility,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    view: RenderView,
) -> Result<RenderDocumentOutput, IrrecoverableError> {
    render_documents_from_source(
        source,
        filename,
        Some(highlight),
        visibility,
        instruments,
        view,
    )
}

fn render_documents_from_source(
    source: &str,
    filename: &str,
    highlight: Option<MeasureHighlight<'_>>,
    visibility: &ResolvedPartVisibility,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    view: RenderView,
) -> Result<RenderDocumentOutput, IrrecoverableError> {
    let enabled_tracks = visibility.rendered_tracks.as_deref();
    let parts = crate::filter_part_list(
        crate::list_parts_from_source(source, filename, instruments)?,
        enabled_tracks,
    );
    let mut score = crate::compile_with_preset(
        source,
        filename,
        instruments,
        visibility.preset_name.as_deref(),
    )?;
    crate::apply_track_filter(&mut score, enabled_tracks);
    let mut diagnostics = crate::collect_measure_diagnostics(&score);
    let expanded = view.score_order.expand(&score)?;
    let highlighted_measure_ranges = highlight.map(|highlight| match &expanded {
        Some(expanded) => expanded.highlight_ranges(
            highlight.written_ranges,
            highlight.sequence_entries.as_ref(),
        ),
        None => highlight.written_ranges.to_vec(),
    });
    let mut result = render_documents(
        &score,
        &parts,
        highlighted_measure_ranges,
        view,
        expanded.as_ref(),
        None,
    )?;
    if let Some(expanded) = expanded {
        for document in &mut result.documents {
            expanded.remap_tags(&mut document.elements);
        }
    }
    diagnostics.extend(result.diagnostics);
    Ok(RenderDocumentOutput {
        documents: result.documents,
        diagnostics,
    })
}

/// Parse, group, apply a resolved part visibility, and export the score as
/// MEI for Verovio to engrave as staff notation (see `mei_export`). Parts
/// outside `visibility.rendered_tracks` get no staff, chord line or verse.
pub fn render_mei_in_order(
    source: &str,
    filename: &str,
    visibility: &ResolvedPartVisibility,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    clef_choice: crate::mei_export::ClefChoice,
    order: ScoreOrder,
) -> Result<crate::mei_export::MeiDocument, IrrecoverableError> {
    let enabled_tracks = visibility.rendered_tracks.as_deref();
    let display_names = crate::filter_part_list(
        crate::list_parts_from_source(source, filename, instruments)?,
        enabled_tracks,
    )
    .into_iter()
    .map(|part| (part.abbreviation, part.display_name))
    .collect();
    let mut score = crate::compile_with_preset(
        source,
        filename,
        instruments,
        visibility.preset_name.as_deref(),
    )?;
    crate::apply_track_filter(&mut score, enabled_tracks);
    score_to_mei_in_order(&score, &display_names, clef_choice, order)
}

pub(crate) fn score_to_mei_in_order(
    score: &Score,
    display_names: &std::collections::HashMap<String, String>,
    clef_choice: crate::mei_export::ClefChoice,
    order: ScoreOrder,
) -> Result<crate::mei_export::MeiDocument, IrrecoverableError> {
    if let Some(expanded) = order.expand(score)? {
        let mut document = crate::mei_export::score_to_mei_with_staves(
            &expanded.score,
            Some(score),
            display_names,
            clef_choice,
        );
        expanded.remap_staff_measures(&mut document.measures);
        return Ok(document);
    }
    Ok(crate::mei_export::score_to_mei(
        score,
        display_names,
        clef_choice,
    ))
}
