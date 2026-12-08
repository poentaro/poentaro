//! A page's invisible click/hover/playback rects come back as hit targets,
//! not drawn elements.
use super::*;
use crate::types::RenderResponse as RenderResponseOut;

const SCORE: &str = r#"parts [
    "Melody" [M]: notes,
    "Words" [W]: lyrics [M],
],

score """
    time=4/4 key=C4 bpm=120 label="A"
    [M] 1 2 3 4
    [W] 你 好 世 界
    """,
"#;

fn page() -> SvgDocument {
    match crate::responses::render_response(
        SCORE,
        &poentaro::ResolvedPartVisibility::default(),
        &[],
        poentaro::RenderView::default(),
    ) {
        RenderResponseOut::Ok { documents, .. } => svg_document_to_wit(&documents[0]),
        RenderResponseOut::Err { .. } => panic!("expected the score to render"),
    }
}

fn count(page: &SvgDocument, role: HitTargetRole) -> usize {
    page.hit_targets
        .iter()
        .filter(|target| target.role == role)
        .count()
}

#[test]
fn every_note_gets_a_click_target_and_a_playback_cursor() {
    let page = page();
    assert_eq!(count(&page, HitTargetRole::NoteClickTarget), 4);
    assert_eq!(count(&page, HitTargetRole::PlaybackCursorRect), 4);
    assert_eq!(count(&page, HitTargetRole::LyricClickTarget), 4);
    assert!(count(&page, HitTargetRole::MeasureClickTarget) >= 1);
}

#[test]
fn a_note_click_target_keeps_its_note_tag() {
    let page = page();
    let notes: Vec<(u32, u32)> = page
        .hit_targets
        .iter()
        .filter(|target| target.role == HitTargetRole::NoteClickTarget)
        .filter_map(|target| match &target.tag {
            Tag::Note(note) => Some((note.source_part_index, note.note_id)),
            _ => None,
        })
        .collect();
    assert_eq!(notes, vec![(0, 0), (0, 1), (0, 2), (0, 3)]);
}

#[test]
fn no_invisible_rect_is_drawn() {
    let page = page();
    let invisible = page
        .elements
        .iter()
        .filter(|element| match &element.kind {
            SvgKind::PlaybackCursorRect(_) => true,
            SvgKind::TransparentRect(rect) => !matches!(
                rect.role,
                TransparentRectRole::SectionLabelBackground
                    | TransparentRectRole::SectionLabelClickTarget
            ),
            _ => false,
        })
        .count();
    assert_eq!(invisible, 0);
}

#[test]
fn the_section_label_box_stays_drawn() {
    let page = page();
    assert!(page.elements.iter().any(|element| matches!(
        &element.kind,
        SvgKind::TransparentRect(rect)
            if rect.role == TransparentRectRole::SectionLabelBackground
    )));
}
