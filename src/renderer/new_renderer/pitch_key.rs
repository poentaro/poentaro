use super::glyph_renderers::{render_note_head, DotState, NoteHeadGlyph, NoteRenderParams};
use crate::ast::parsed::{Accidental, NumberedPitch};
use crate::compositor::types::{AbsoluteContent, AbsoluteElement, FontFamily};
use crate::renderer::new_types::SvgDocument;

/// A pitch-entry key's engraved degree and its spoken label.
pub struct PitchKeyRender {
    pub document: SvgDocument,
    pub label: String,
}

/// Engrave an isolated scale degree using the score's note-head and octave-dot glyphs.
pub fn render_pitch_key(pitch: &NumberedPitch, octave: i8) -> PitchKeyRender {
    let font_size = 14.0;
    let font_family = FontFamily::Monospace;
    let digit = pitch.to_digit();
    let width =
        crate::font_metrics::text_width_for_family(font_family, &digit.to_string(), font_size);
    let half_height = font_size * (1.0 + f32::from(octave.unsigned_abs().max(1)) * 0.3);
    let anchor = AbsoluteElement {
        x: 2.0,
        y: half_height,
        content: AbsoluteContent::NoteHead {
            pitch: pitch.clone(),
            accidental: Accidental::Natural,
            octave,
            dotted: false,
            double_dotted: false,
            fermata: false,
            accent: false,
            head_label: None,
        },
    };
    let glyph = NoteHeadGlyph {
        pitch,
        accidental: &Accidental::Natural,
        head_label: None,
    };
    let document = SvgDocument {
        width_pt: width + 4.0,
        height_pt: half_height * 2.0,
        elements: render_note_head(
            &anchor,
            &glyph,
            octave,
            &DotState::new(false, false),
            &NoteRenderParams {
                accent: false,
                base_font_size: &font_size,
                note_number_width: &width,
                bold: false,
                italic: false,
                underline: false,
                font_family,
            },
        ),
    };
    let label = match octave {
        -1 => format!("{digit}, lower octave"),
        0 => digit.to_string(),
        1 => format!("{digit}, upper octave"),
        ..=-2 => format!("{digit}, {} octaves down", octave.unsigned_abs()),
        2.. => format!("{digit}, {octave} octaves up"),
    };
    PitchKeyRender { document, label }
}
