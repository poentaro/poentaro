use super::*;
use crate::renderer::new_types::{SvgKind, SvgVariant};

const DEMO: &str = include_str!("../../demo/19-accents.poentaro");

#[test]
fn accents_align_with_their_own_note_heads_in_each_part() {
    let output = render_documents_from_source_with_visibility(
        DEMO,
        "accents.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);

    let elements = &output.documents[0].elements;
    let accents: Vec<_> = elements
        .iter()
        .filter(|element| element.variant == Some(SvgVariant::Accent))
        .collect();
    assert_eq!(accents.len(), 6);

    let mut notes: Vec<_> = elements
        .iter()
        .filter(|element| {
            element.variant == Some(SvgVariant::NoteHead)
                && matches!(element.kind, SvgKind::Text { .. })
        })
        .collect();
    notes.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x)));

    // Melody's sustained 1 and upper-octave 5, then Harmony's low 6.
    assert_eq!(notes.len(), 14);
    for (index, note) in notes.into_iter().enumerate() {
        let SvgKind::Text { font_size, .. } = note.kind else {
            unreachable!();
        };
        let side_count = accents
            .iter()
            .filter(|accent| {
                let SvgKind::Line { x2, y2, .. } = accent.kind else {
                    panic!("accent must be drawn with lines");
                };
                (0.0..font_size).contains(&(x2 - note.x))
                    && (0.5 * font_size..1.75 * font_size).contains(&(note.y - y2))
            })
            .count();
        let expected = if matches!(index, 0 | 4 | 8) { 2 } else { 0 };
        assert_eq!(side_count, expected, "note index {index}");
    }
}

#[test]
fn a_repeat_atom_does_not_inherit_an_accent() {
    let source = DEMO.replace("[M] 1> - 2 3", "[M] 1> r 2 3");
    let output = render_svgs_from_source(&source, "accents.poentaro", &[]).unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    assert_eq!(
        output
            .svgs
            .concat()
            .matches("data-variant=\"accent\"")
            .count(),
        6
    );
}

#[test]
fn stacked_articulations_leave_room_above_an_octave_dot() {
    let output = render_documents_from_source_with_visibility(
        DEMO,
        "accents.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();
    let elements = &output.documents[0].elements;
    let fermata = elements
        .iter()
        .find(|element| {
            element.variant == Some(SvgVariant::Fermata)
                && matches!(element.kind, SvgKind::Circle { .. })
        })
        .unwrap();
    let octave_dot = elements
        .iter()
        .find(|element| {
            element.variant == Some(SvgVariant::NoteHead)
                && (element.x - fermata.x).abs() < 0.01
                && matches!(element.kind, SvgKind::Circle { .. })
        })
        .unwrap();
    let accent = elements
        .iter()
        .filter(|element| {
            let SvgKind::Line { x2, .. } = element.kind else {
                return false;
            };
            let center_x = (element.x + x2) / 2.0;
            element.variant == Some(SvgVariant::Accent) && (center_x - fermata.x).abs() < 0.01
        })
        .collect::<Vec<_>>();
    assert_eq!(accent.len(), 2);
    assert!(accent
        .iter()
        .all(|side| side.y > fermata.y + 6.0 && side.y < octave_dot.y - 6.0));
}
