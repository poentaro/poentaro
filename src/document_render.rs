#[path = "document_render_order.rs"]
mod order;
use crate::renderer::new_renderer::render_new;
use crate::renderer::new_types::SvgDocument;
use order::ExpandedScore;

#[cfg(feature = "midi")]
#[path = "document_render_input_preview.rs"]
mod input_preview;
#[cfg(feature = "midi")]
pub(crate) use input_preview::render_rhythm_preview;
#[cfg(feature = "midi")]
use input_preview::InputPreview;
#[cfg(feature = "midi")]
use input_preview::RhythmCursor;
#[cfg(feature = "midi")]
pub use input_preview::{render_pitch_input, PitchInputRender};
pub use order::ScoreOrder;

use crate::ast::grouped::Score;
use crate::compiler::NoteLabels;
use crate::error::IrrecoverableError;
use crate::excerpt::ExportScope;
use crate::filters::ResolvedPartVisibility;
use crate::grid_layout::{MeasureRange, PageLayout};
use crate::part_info::PartInfo;
use std::ops::RangeInclusive;

/// Output of a successful render: typed SVG document tree and any diagnostics.
#[derive(Debug)]
pub struct RenderDocumentOutput {
    /// One typed SVG document per page.
    pub documents: Vec<SvgDocument>,
    /// Diagnostics collected during grouping (e.g. lyrics underflow).
    pub diagnostics: Vec<crate::error::Diagnostic>,
}

/// Typed SVG document trees plus any diagnostics found during layout (e.g.
/// `WarningKind::MeasureOverflow`) — merged by callers on top of
/// `collect_measure_diagnostics`'s pre-layout, grouped-`Score` diagnostics.
struct DocumentsResult {
    documents: Vec<SvgDocument>,
    diagnostics: Vec<crate::error::Diagnostic>,
}

enum DocumentOrder<'a> {
    Written,
    Expanded(&'a ExpandedScore),
    #[cfg(feature = "midi")]
    Input(InputPreview),
    #[cfg(feature = "midi")]
    Rhythm(InputPreview, RhythmCursor<'a>),
}

impl DocumentOrder<'_> {
    fn compile(&self, score: &Score) -> crate::compiler::CompileResult {
        match self {
            Self::Written => crate::compiler::compile(score),
            Self::Expanded(expanded) => {
                crate::compiler::compile_expanded(score, &expanded.score, &expanded.origins)
            }
            #[cfg(feature = "midi")]
            Self::Input(preview) | Self::Rhythm(preview, _) => preview.compile(score),
        }
    }

    fn annotate_cursors(
        self,
        _score: &Score,
        _blocks: &[crate::compiler::MeasureBlock],
        pages: &mut [crate::grid_layout::types::GridPage],
    ) {
        match self {
            Self::Expanded(expanded) => {
                for target in pages
                    .iter_mut()
                    .flat_map(|page| &mut page.playback_cursor_targets)
                {
                    target.sequence_entry_index = expanded
                        .origins
                        .get(target.measure_index)
                        .and_then(|origin| origin.sequence_entry_index);
                }
            }
            #[cfg(feature = "midi")]
            Self::Rhythm(_, cursor) => {
                *cursor.timings = crate::midi::rhythm_preview_cursors(
                    _score,
                    _blocks,
                    cursor.timeline,
                    pages,
                    cursor.latest_onset,
                );
            }
            _ => {}
        }
    }
}

impl<'a> From<Option<&'a ExpandedScore>> for DocumentOrder<'a> {
    fn from(expanded: Option<&'a ExpandedScore>) -> Self {
        expanded.map_or(Self::Written, Self::Expanded)
    }
}

/// Lays `score` out on `page_layout` and renders each page, with
/// `highlighted_measure_ranges` (disjoint, inclusive) highlighted.
fn render_documents(
    score: &Score,
    parts: &[PartInfo],
    highlighted_measure_ranges: Option<Vec<MeasureRange>>,
    view: RenderView,
    order: DocumentOrder<'_>,
) -> Result<DocumentsResult, IrrecoverableError> {
    let compile_result = order.compile(score);
    let RenderView {
        note_labels,
        page_layout,
        ..
    } = view;
    let written_score = score;
    let score = match &order {
        DocumentOrder::Expanded(expanded) => &expanded.score,
        _ => score,
    };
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
        sections,
    } = crate::grid_layout::layout(
        &compile_result,
        &config,
        &header,
        page_layout,
        highlighted_measure_ranges,
    );
    order.annotate_cursors(score, &compile_result.blocks, &mut grid_pages);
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
        documents: with_sections(render_new(&abs, &config), sections),
        diagnostics,
    })
}

/// `documents`, each with its page's sections.
fn with_sections(
    documents: Vec<SvgDocument>,
    sections: Vec<Vec<crate::grid_layout::PageSection>>,
) -> Vec<SvgDocument> {
    documents
        .into_iter()
        .zip(sections)
        .map(|(document, sections)| SvgDocument {
            sections,
            ..document
        })
        .collect()
}

#[cfg(feature = "pdf")]
pub(crate) fn render_pdf_pages(
    score: &Score,
    parts: &[PartInfo],
    view: RenderView,
) -> Result<Vec<String>, IrrecoverableError> {
    let expanded = view.score_order.expand(score)?;
    let result = render_documents(score, parts, None, view, expanded.as_ref().into())?;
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
    render_excerpt_from_source(
        source,
        filename,
        ExportScope::whole(visibility),
        instruments,
        view,
    )
}

/// Like [`render_documents_from_source_with_visibility`], drawing only the
/// scope's excerpt (see [`crate::excerpt`]) when it has one.
pub fn render_excerpt_from_source(
    source: &str,
    filename: &str,
    scope: ExportScope<'_>,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    view: RenderView,
) -> Result<RenderDocumentOutput, IrrecoverableError> {
    render_documents_from_source(source, filename, scope, None, instruments, view)
}

/// Which measures the preview highlights in each score order.
pub struct MeasureHighlight<'a> {
    pub written_ranges: &'a [MeasureRange],
    pub sequence_entries: Option<Vec<RangeInclusive<usize>>>,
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
        ExportScope::whole(visibility),
        Some(highlight),
        instruments,
        view,
    )
}

fn render_documents_from_source(
    source: &str,
    filename: &str,
    scope: ExportScope<'_>,
    highlight: Option<MeasureHighlight<'_>>,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    view: RenderView,
) -> Result<RenderDocumentOutput, IrrecoverableError> {
    let ExportScope {
        visibility,
        excerpt,
    } = scope;
    let enabled_tracks = visibility.rendered_tracks.as_deref();
    let parts = crate::filter_part_list(
        crate::list_parts_from_source(source, filename, instruments)?,
        enabled_tracks,
    );
    let score = crate::excerpt::cut(
        crate::filters::compile_visible_score(source, filename, instruments, visibility)?,
        excerpt,
    )?;
    let mut diagnostics = crate::collect_measure_diagnostics(&score);
    let expanded = view.score_order.expand(&score)?;
    let highlighted_measure_ranges = highlight.map(|highlight| match &expanded {
        Some(expanded) => expanded.highlight_ranges(
            highlight.written_ranges,
            highlight.sequence_entries.as_deref(),
        ),
        None => highlight.written_ranges.to_vec(),
    });
    let mut result = render_documents(
        &score,
        &parts,
        highlighted_measure_ranges,
        view,
        expanded.as_ref().into(),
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

/// Parse, group, cut to the scope's parts and measures, and export the score as
/// MEI for Verovio to engrave as staff notation (see `mei_export`). Parts
/// outside `visibility.rendered_tracks` get no staff, chord line or verse.
pub fn render_mei_in_order(
    source: &str,
    filename: &str,
    scope: ExportScope<'_>,
    instruments: &[crate::parser::parts_parser::InstrumentInfo],
    clef_choice: crate::mei_export::ClefChoice,
    order: ScoreOrder,
) -> Result<crate::mei_export::MeiDocument, IrrecoverableError> {
    let ExportScope {
        visibility,
        excerpt,
    } = scope;
    let enabled_tracks = visibility.rendered_tracks.as_deref();
    let display_names = crate::filter_part_list(
        crate::list_parts_from_source(source, filename, instruments)?,
        enabled_tracks,
    )
    .into_iter()
    .map(|part| (part.abbreviation, part.display_name))
    .collect();
    let score = crate::excerpt::cut(
        crate::filters::compile_visible_score(source, filename, instruments, visibility)?,
        excerpt,
    )?;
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
