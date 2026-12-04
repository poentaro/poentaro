use super::glyph_weight;
use crate::compositor::types::{AbsoluteContent, AbsoluteElement};
use crate::compositor::types::{DominantBaseline, FontFamily, TextAnchor};
use crate::font_metrics::{
    advance_width_for_family, is_cjk_char, text_vertical_extent, text_width_for_family,
};
use crate::renderer::new_renderer::GlyphStyle;
use crate::renderer::new_types::{SvgElement, SvgKind, SvgVariant, Tag};

pub(in crate::renderer::new_renderer) fn render_lyric(
    elem: &AbsoluteElement,
    s: &str,
    base_font_size: &f32,
    cjk_font_size: &f32,
    style: GlyphStyle,
    font_family: FontFamily,
) -> Vec<SvgElement> {
    let font_size = crate::font_metrics::lyric_font_size(s, *base_font_size, *cjk_font_size);
    let (ruby, playback_note) = match &elem.content {
        AbsoluteContent::Lyric {
            ruby,
            playback_note,
            ..
        } => (ruby.as_deref(), *playback_note),
        _ => (None, None),
    };
    let ruby = ruby.map(|ruby| {
        let ruby_font_size = crate::font_metrics::lyric_ruby_font_size(*cjk_font_size);
        SvgElement {
            // Centred over the syllable, just above its top.
            x: elem.x + text_width_for_family(font_family, s, font_size) * 0.5,
            y: elem.y
                - font_size * 0.5
                - crate::font_metrics::lyric_ruby_gap_pt(*cjk_font_size)
                - ruby_font_size * 0.5,
            variant: Some(SvgVariant::Lyric),
            kind: SvgKind::Text {
                content: ruby.to_string(),
                font_size: ruby_font_size,
                anchor: TextAnchor::Middle,
                baseline: DominantBaseline::Middle,
                font: font_family,
                weight: glyph_weight(style.bold),
                italic: style.italic,
                underline: false,
            },
        }
    });
    let syllable = SvgElement {
        x: elem.x,
        y: elem.y,
        variant: Some(SvgVariant::Lyric),
        kind: SvgKind::Text {
            content: s.to_string(),
            font_size,
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            // Defaults to `FontFamily::Serif` — despite the name, shared with
            // the song title's font, not exclusive to it (see its doc comment
            // in `src/compositor/types.rs`) — but overridable via
            // `Metadata::lyrics.font_family`.
            font: font_family,
            weight: glyph_weight(style.bold),
            italic: style.italic,
            underline: style.underline,
        },
    };
    if let Some(note) = playback_note.filter(|_| !s.is_empty()) {
        let mut children = Vec::with_capacity(3);
        children.push(lyric_playback_rect(&syllable, ruby.as_ref()));
        children.extend(std::iter::once(syllable).chain(ruby));
        return vec![SvgElement {
            x: elem.x,
            y: elem.y,
            variant: None,
            kind: SvgKind::Group {
                children,
                tag: Some(Tag::PlaybackLyric {
                    source_part_index: note.source_part_index,
                    note_id: note.note_id,
                    sequence_entry_index: note.sequence_entry_index,
                }),
            },
        }];
    }
    std::iter::once(syllable).chain(ruby).collect()
}

fn lyric_playback_rect(syllable: &SvgElement, ruby: Option<&SvgElement>) -> SvgElement {
    const PADDING: f32 = 3.0;

    let (mut left, mut right, mut top, mut bottom) =
        (syllable.x, syllable.x, syllable.y, syllable.y);
    for glyph in std::iter::once(syllable).chain(ruby) {
        let SvgKind::Text {
            content,
            font,
            font_size,
            anchor,
            ..
        } = &glyph.kind
        else {
            continue;
        };
        // A browser can use a fallback for ideographs missing from the
        // selected font. Allow a full em for those glyphs.
        let width: f32 = content
            .chars()
            .map(|ch| {
                let advance = advance_width_for_family(*font, ch, *font_size);
                if is_cjk_char(ch) {
                    advance.max(*font_size)
                } else {
                    advance
                }
            })
            .sum();
        let height = text_vertical_extent(*font, *font_size);
        let x = if *anchor == TextAnchor::Middle {
            glyph.x - width * 0.5
        } else {
            glyph.x
        };
        left = left.min(x);
        right = right.max(x + width);
        top = top.min(glyph.y - height * 0.5);
        bottom = bottom.max(glyph.y + height * 0.5);
    }
    SvgElement {
        x: left - PADDING,
        y: top - PADDING,
        variant: Some(SvgVariant::Lyric),
        kind: SvgKind::PlaybackCursorRect {
            width: right - left + 2.0 * PADDING,
            height: bottom - top + 2.0 * PADDING,
        },
    }
}

/// Renders a standalone `lyrics` part's whole verse line, left-aligned at
/// `elem.x` (the measure's left edge), since it spans the full measure width
/// instead of being positioned per note like [`render_lyric`].
pub(in crate::renderer::new_renderer) fn render_lyric_line(
    elem: &AbsoluteElement,
    s: &str,
    base_font_size: &f32,
    cjk_font_size: &f32,
    style: GlyphStyle,
    font_family: FontFamily,
) -> Vec<SvgElement> {
    vec![SvgElement {
        x: elem.x,
        y: elem.y,
        variant: Some(SvgVariant::Lyric),
        kind: SvgKind::Text {
            content: s.to_string(),
            font_size: crate::font_metrics::lyric_font_size(s, *base_font_size, *cjk_font_size),
            anchor: TextAnchor::Start,
            baseline: DominantBaseline::Middle,
            font: font_family,
            weight: glyph_weight(style.bold),
            italic: style.italic,
            underline: style.underline,
        },
    }]
}
