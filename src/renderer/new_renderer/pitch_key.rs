use super::glyph_renderers::{render_note_head, DotState, NoteHeadGlyph, NoteRenderParams};
use crate::ast::parsed::{Accidental, NumberedPitch};
use crate::compositor::types::{AbsoluteContent, AbsoluteElement, FontFamily};
use crate::renderer::new_types::SvgDocument;

/// A pitch-entry key's engraved degree and its spoken label.
pub struct PitchKeyRender {
    pub document: SvgDocument,
    pub label: String,
}

/// Engrave an isolated scale degree using the score's note-head, accidental
/// and octave-dot glyphs.
pub fn render_pitch_key(
    pitch: &NumberedPitch,
    accidental: &Accidental,
    octave: i8,
) -> PitchKeyRender {
    let font_size = 14.0;
    let font_family = FontFamily::Monospace;
    let digit = pitch.to_digit();
    let width =
        crate::font_metrics::text_width_for_family(font_family, &digit.to_string(), font_size);
    // The accidental leads the digit, drawn to the left of the anchor.
    let accidental_width =
        crate::font_metrics::accidental_width_for_family(font_family, accidental, font_size);
    let half_height = font_size * (1.0 + f32::from(octave.unsigned_abs().max(1)) * 0.3);
    let anchor = AbsoluteElement {
        x: 2.0 + accidental_width,
        y: half_height,
        content: AbsoluteContent::NoteHead {
            pitch: pitch.clone(),
            accidental: accidental.clone(),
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
        accidental,
        head_label: None,
    };
    let document = SvgDocument {
        sections: vec![],
        width_pt: accidental_width + width + 4.0,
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
    let degree = match accidental {
        Accidental::Sharp => format!("sharp {digit}"),
        Accidental::Flat => format!("flat {digit}"),
        Accidental::Natural => digit.to_string(),
    };
    let label = match octave {
        -1 => format!("{degree}, lower octave"),
        0 => degree,
        1 => format!("{degree}, upper octave"),
        ..=-2 => format!("{degree}, {} octaves down", octave.unsigned_abs()),
        2.. => format!("{degree}, {octave} octaves up"),
    };
    PitchKeyRender { document, label }
}
