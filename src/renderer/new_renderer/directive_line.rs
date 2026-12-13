use crate::ast::parsed::Offset;
use crate::compositor::types::{
    AbsoluteElement, DominantBaseline, FontFamily, FontWeight, TextAnchor, TextSpan,
};
use crate::font_metrics::{annotation_x_offset, directive_line_width, ANNOTATION_FONT_SIZE};
use crate::renderer::new_types::{
    SvgElement, SvgKind, SvgVariant, Tag, TransparentRectRole, TspanData,
};

fn spans_to_tspans(spans: &[TextSpan]) -> Vec<TspanData> {
    spans
        .iter()
        .map(|s| TspanData {
            content: s.content.clone(),
            bold: s.bold,
            italic: s.italic,
            underline: s.underline,
            font_size: if (s.font_size - 12.0).abs() < 0.001 {
                None
            } else {
                Some(s.font_size)
            },
        })
        .collect()
}

pub(super) struct DirectiveLineArgs<'a> {
    pub annotation: Option<&'a str>,
    pub bar_number: &'a Option<TextSpan>,
    pub bar_number_font_family: FontFamily,
    pub label: &'a Option<String>,
    pub label_font_size: f32,
    pub label_bold: bool,
    pub label_italic: bool,
    pub label_underline: bool,
    pub label_font_family: FontFamily,
    pub label_box_height: f32,
    pub spans: &'a [TextSpan],
    pub key_text_width: Option<f32>,
    pub spans_font_family: FontFamily,
    pub spans_x_offset: f32,
    pub label_x_offset: f32,
    pub apply_row_offset: bool,
    pub directive_measure_index: Option<usize>,
    pub directive_row_offset: Offset,
}

pub(super) fn render_directive_line(
    elem: &AbsoluteElement,
    args: &DirectiveLineArgs,
) -> Vec<SvgElement> {
    let (row_x, row_y) = if args.apply_row_offset {
        (
            elem.x + args.directive_row_offset.x as f32,
            elem.y + args.directive_row_offset.y as f32,
        )
    } else {
        (elem.x, elem.y)
    };

    let bar_number_element = args.bar_number.as_ref().map(|span| SvgElement {
        x: row_x,
        y: row_y,
        variant: Some(SvgVariant::DirectiveLine),
        kind: SvgKind::TextWithTspans {
            font_size: 12.0,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: args.bar_number_font_family,
            spans: spans_to_tspans(std::slice::from_ref(span)),
        },
    });

    let directive_elements = render_musical_directives(args, row_x, row_y);
    let line_width = directive_line_width(
        args.bar_number.as_ref(),
        args.label.as_deref(),
        args.spans,
        args.label_font_size,
        args.label_bold,
    );
    let mut elements = match args.label {
        Some(label_str) => {
            vec![render_section_label_group(
                elem,
                &SectionLabelGroupArgs {
                    label_str,
                    measure_index: args.directive_measure_index,
                    row_x,
                    row_y,
                    label_x: row_x + args.label_x_offset,
                    label_font_size: args.label_font_size,
                    label_bold: args.label_bold,
                    label_italic: args.label_italic,
                    label_underline: args.label_underline,
                    label_font_family: args.label_font_family,
                    label_box_height: args.label_box_height,
                    line_width,
                },
                SectionLabelSiblingElements {
                    bar_number_element,
                    directive_elements,
                },
            )]
        }
        None => bar_number_element
            .into_iter()
            .chain(directive_elements)
            .collect(),
    };
    if let Some(text) = args.annotation {
        elements.push(render_annotation(
            text,
            row_x + annotation_x_offset(line_width),
            row_y,
        ));
    }
    elements
}

fn render_musical_directives(args: &DirectiveLineArgs, row_x: f32, row_y: f32) -> Vec<SvgElement> {
    let x = row_x + args.spans_x_offset;
    let text = |x, spans| SvgElement {
        x,
        y: row_y,
        variant: Some(SvgVariant::DirectiveLine),
        kind: SvgKind::TextWithTspans {
            font_size: 12.0,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: args.spans_font_family,
            spans: spans_to_tspans(spans),
        },
    };
    let (Some(width), Some((key, rest))) = (args.key_text_width, args.spans.split_first()) else {
        return vec![text(x, args.spans)];
    };
    let key_text = text(x, std::slice::from_ref(key));
    let mut elements = vec![key_highlight(&key_text, width), key_text];
    if !rest.is_empty() {
        elements.push(text(x + crate::font_metrics::span_width(key), rest));
    }
    elements
}

fn key_highlight(text: &SvgElement, width: f32) -> SvgElement {
    const PADDING: f32 = 2.0;
    const HEIGHT: f32 = 14.0;
    SvgElement {
        x: text.x - PADDING,
        y: text.y - HEIGHT / 2.0,
        variant: None,
        kind: SvgKind::FilledRect {
            width: width + 2.0 * PADDING,
            height: HEIGHT,
            fill: "#ffe08a",
        },
    }
}

fn render_annotation(text: &str, x: f32, y: f32) -> SvgElement {
    SvgElement {
        x,
        y,
        variant: Some(SvgVariant::DirectiveLine),
        kind: SvgKind::Text {
            content: text.to_owned(),
            font_size: ANNOTATION_FONT_SIZE,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: FontFamily::SansSerif,
            weight: FontWeight::Normal,
            italic: false,
            underline: false,
        },
    }
}

/// A tempo change's extender: evenly spaced dots on the marking's baseline,
/// moved by `directive_row_offset` like the rest of the directive row.
pub(super) fn render_tempo_extender(
    elem: &AbsoluteElement,
    width: f32,
    directive_row_offset: Offset,
) -> Vec<SvgElement> {
    const DOT_SPACING: f32 = 4.0;
    let x = elem.x + directive_row_offset.x as f32;
    let y = elem.y + directive_row_offset.y as f32 + ANNOTATION_FONT_SIZE * 0.25;
    let count = (width / DOT_SPACING).floor() as usize + 1;
    (0..count)
        .map(|index| SvgElement {
            x: x + index as f32 * DOT_SPACING,
            y,
            variant: Some(SvgVariant::DirectiveLine),
            kind: SvgKind::Circle { r: 0.6 },
        })
        .collect()
}

/// The directive-line elements a section-label group wraps alongside the
/// label's own text/box, so they move together under `directive_row_offset`.
struct SectionLabelSiblingElements {
    bar_number_element: Option<SvgElement>,
    directive_elements: Vec<SvgElement>,
}

/// Where a section label's own text/box and its full-line click target sit,
/// relative to the row.
struct SectionLabelGroupArgs<'a> {
    label_str: &'a str,
    measure_index: Option<usize>,
    row_x: f32,
    row_y: f32,
    label_x: f32,
    label_font_size: f32,
    label_bold: bool,
    label_italic: bool,
    label_underline: bool,
    label_font_family: FontFamily,
    /// See `AbsoluteContent::DirectiveLine::label_box_height` — already
    /// includes `Metadata::section_label.vertical_padding_pt`, so this is
    /// the box's real drawn height, not just `section_label_box_height`'s
    /// font-size-scaled figure.
    label_box_height: f32,
    line_width: f32,
}

fn render_section_label_group(
    elem: &AbsoluteElement,
    args: &SectionLabelGroupArgs,
    siblings: SectionLabelSiblingElements,
) -> SvgElement {
    let bg_width = crate::font_metrics::section_label_box_width(
        args.label_str,
        args.label_font_size,
        args.label_bold,
    );
    let bg_height = args.label_box_height;
    // Covers the whole directive line (bar number through trailing spans),
    // not just the label box, so the group has no unpainted gap for a click
    // to fall through — see `TransparentRectRole::SectionLabelClickTarget`.
    let click_target = SvgElement {
        x: args.row_x,
        y: args.row_y - bg_height / 2.0,
        variant: None,
        kind: SvgKind::TransparentRect {
            width: args.line_width,
            height: bg_height,
            role: TransparentRectRole::SectionLabelClickTarget,
        },
    };
    let label_element = SvgElement {
        x: args.label_x,
        y: args.row_y,
        variant: None,
        kind: SvgKind::TextWithTspans {
            font_size: args.label_font_size,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: args.label_font_family,
            spans: vec![TspanData {
                content: args.label_str.to_string(),
                bold: args.label_bold,
                italic: args.label_italic,
                underline: args.label_underline,
                font_size: None,
            }],
        },
    };
    let mut children: Vec<SvgElement> = vec![click_target];
    children.extend(siblings.bar_number_element);
    children.push(SvgElement {
        x: args.label_x - crate::font_metrics::section_label_box_padding(args.label_font_size),
        y: args.row_y - bg_height / 2.0,
        variant: None,
        kind: SvgKind::TransparentRect {
            width: bg_width,
            height: bg_height,
            role: TransparentRectRole::SectionLabelBackground,
        },
    });
    children.push(label_element);
    children.extend(siblings.directive_elements);
    SvgElement {
        x: elem.x,
        y: elem.y,
        variant: None,
        kind: SvgKind::Group {
            tag: Some(Tag::SectionLabel {
                label: args.label_str.to_string(),
                measure_index: args.measure_index,
                sequence_entry_index: None,
            }),
            children,
        },
    }
}
