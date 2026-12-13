use super::{section_label_box_width, span_width, TextSpan, DIRECTIVE_LINE_ELEMENT_GAP};

/// The musical directives that follow the bar number and section label.
/// Use the same styled spans for measuring and rendering the line.
pub(crate) fn musical_directive_spans(
    key: Option<&str>,
    bpm: Option<u32>,
    time_signature: Option<(u32, u32)>,
) -> Vec<TextSpan> {
    let mut spans = Vec::new();
    if let Some(key_str) = key {
        spans.push(TextSpan {
            content: format!("  {key_str}"),
            bold: true,
            italic: false,
            underline: false,
            font_size: 12.0,
        });
    }
    // Keep two spaces beside the highlighted key, even in SVG viewers
    // that collapse ordinary whitespace across adjacent spans.
    let gap = if key.is_some() { "\u{a0}\u{a0}" } else { "  " };
    if let Some(b) = bpm {
        spans.push(TextSpan {
            content: format!("{gap}\u{2669}={b}"),
            bold: false,
            italic: false,
            underline: false,
            font_size: 12.0,
        });
    }
    if let Some((n, d)) = time_signature {
        spans.push(TextSpan {
            content: format!("{gap}{n}/{d}"),
            bold: false,
            italic: false,
            underline: false,
            font_size: 12.0,
        });
    }
    spans
}

/// Total rendered width (points) of a directive line's bar number, section
/// label box, and trailing spans, laid out left-to-right in that order.
/// Mirrors the offset math in
/// `coordinate_resolver::content_conversion::directive_line_content` (the
/// authoritative positioning logic) — kept here so that layer and
/// `grid_layout::layout_decoration` (which must reserve width for this line
/// before rendering happens) share one implementation.
pub(crate) fn directive_line_width(
    bar_number: Option<&TextSpan>,
    label: Option<&str>,
    spans: &[TextSpan],
    section_label_font_size: f32,
    section_label_bold: bool,
) -> f32 {
    let bar_number_width = bar_number.map(span_width).unwrap_or(0.0);
    let spans_width: f32 = spans.iter().map(span_width).sum();
    match label {
        Some(label_str) => {
            let label_x_offset = if bar_number.is_some() {
                bar_number_width + DIRECTIVE_LINE_ELEMENT_GAP
            } else {
                0.0
            };
            let label_box_right = label_x_offset
                + section_label_box_width(label_str, section_label_font_size, section_label_bold);
            let spans_x_offset = label_box_right + DIRECTIVE_LINE_ELEMENT_GAP;
            bar_number_width
                .max(label_box_right)
                .max(spans_x_offset + spans_width)
        }
        None if bar_number.is_some() && !spans.is_empty() => {
            bar_number_width + DIRECTIVE_LINE_ELEMENT_GAP + spans_width
        }
        None => bar_number_width + spans_width,
    }
}

pub(crate) const ANNOTATION_FONT_SIZE: f32 = 12.0;

pub(crate) fn annotation_x_offset(directives_width: f32) -> f32 {
    if directives_width > 0.0 {
        directives_width + DIRECTIVE_LINE_ELEMENT_GAP
    } else {
        0.0
    }
}
