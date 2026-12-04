use super::*;

/// Collects the left edge of the painted degree digit in document order.
/// For a chord, the digit may follow an accidental in the same text run.
fn collect_degree_ink_x(
    elements: &[renderer::new_types::SvgElement],
    variant: renderer::new_types::SvgVariant,
    out: &mut Vec<(f32, String)>,
) {
    use compositor::types::TextAnchor;
    use renderer::new_types::SvgKind;

    for elem in elements {
        if elem.variant == Some(variant) {
            if let SvgKind::Text {
                content,
                font_size,
                anchor,
                font,
                ..
            } = &elem.kind
            {
                let text_width = font_metrics::monospace_text_width(content, *font_size);
                let leading_x = match anchor {
                    TextAnchor::Start => elem.x,
                    TextAnchor::Middle => elem.x - text_width / 2.0,
                    TextAnchor::End => elem.x - text_width,
                };
                let accidental = if variant == renderer::new_types::SvgVariant::ChordSymbol {
                    font_metrics::chord_leading_accidental(content)
                } else {
                    ""
                };
                let digit = content
                    .strip_prefix(accidental)
                    .and_then(|degree| degree.chars().next())
                    .expect("expected a degree digit");
                let accidental_width = font_metrics::monospace_text_width(accidental, *font_size);
                let bearing = font_metrics::glyph_left_bearing_for_family(*font, digit, *font_size);
                out.push((leading_x + accidental_width + bearing, content.clone()));
            }
        }
        if let SvgKind::Group { children, .. } = &elem.kind {
            collect_degree_ink_x(children, variant, out);
        }
    }
}

/// A chord symbol wider than a single digit (e.g. `2m`) must still have its
/// root digit line up with the note it annotates — a reader visually
/// compares `[c] 1 2m 3m 4` against `[n] 1 2 3 4` column by column, not box
/// center against box center.
#[test]
fn wide_chord_symbols_align_their_root_digit_with_the_note() {
    let input = r#"parts ["c": chords, "n": notes],

score """
    [c] 1 2m 3m 4
    [n] 1 2 3 4
    """,
"#;

    let output = render_documents_from_source_with_visibility(
        input,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();

    let mut chords = Vec::new();
    let mut notes = Vec::new();
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::ChordSymbol,
        &mut chords,
    );
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::NoteHead,
        &mut notes,
    );

    assert_eq!(chords.len(), 4, "expected 4 chord symbols, got {chords:?}");
    assert_eq!(notes.len(), 4, "expected 4 note heads, got {notes:?}");

    for ((chord_x, chord_text), (note_x, note_text)) in chords.iter().zip(notes.iter()) {
        assert!(
            (chord_x - note_x).abs() < 0.01,
            "chord {chord_text:?} (leading x={chord_x}) should align with note \
             {note_text:?} (leading x={note_x})",
        );
    }
}

/// A chord's root accidental draws *left* of its degree (`♯1m`, like a note
/// head's `♯1`), hanging into the column's accidental lead, so the degree
/// itself — not the accidental — lines up with the note on the same beat.
#[test]
fn chord_root_accidentals_lead_the_degree_which_aligns_with_the_note() {
    let input = r#"parts ["c": chords, "n": notes],

score """
    [c] 1#m 2 3b7 4/5b
    [n] 1 2 3 4
    """,
"#;

    let output = render_documents_from_source_with_visibility(
        input,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();

    let mut chords = Vec::new();
    let mut notes = Vec::new();
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::ChordSymbol,
        &mut chords,
    );
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::NoteHead,
        &mut notes,
    );

    let chord_texts: Vec<&str> = chords.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        chord_texts,
        vec!["\u{266F}1m", "2", "\u{266D}3\u{2077}", "4/\u{266D}5"]
    );
    assert_eq!(notes.len(), 4, "expected 4 note heads, got {notes:?}");

    for ((degree_x, chord_text), (note_x, note_text)) in chords.iter().zip(notes.iter()) {
        assert!(
            (degree_x - note_x).abs() < 0.01,
            "chord {chord_text:?} (degree x={degree_x}) should align with note \
             {note_text:?} (leading x={note_x})",
        );
    }
}

#[test]
fn notes_and_chords_parts_align_on_the_same_beat() {
    let input = r#"parts ["a": notes, "b": chords],

score """
    [a] 1
    [b] 1
    """,
"#;

    let output = render_documents_from_source_with_visibility(
        input,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();

    let mut chords = Vec::new();
    let mut notes = Vec::new();
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::ChordSymbol,
        &mut chords,
    );
    collect_degree_ink_x(
        &output.documents[0].elements,
        renderer::new_types::SvgVariant::NoteHead,
        &mut notes,
    );

    let (chord_x, _) = chords.first().expect("expected a chord symbol");
    let (note_x, _) = notes.first().expect("expected a note head");

    assert!(
        (chord_x - note_x).abs() < 0.01,
        "the note head and the chord symbol occupying the same beat should share \
         the same visual x position (note at x={note_x}, chord at x={chord_x})"
    );
}
