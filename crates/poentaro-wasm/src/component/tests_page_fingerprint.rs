//! The page fingerprint the preview uses to keep unchanged pages.
use super::*;
use crate::types::RenderResponse as RenderResponseOut;

fn fingerprints(notes: &str) -> Vec<u64> {
    let source = format!(
        r#"parts ["Melody" [M]: notes],

score """
    time=4/4 key=C4 bpm=120
    [M] {notes}
    """,
"#
    );
    match crate::responses::render_response(
        &source,
        &poentaro::ResolvedPartVisibility::default(),
        &[],
        poentaro::RenderView::default(),
    ) {
        RenderResponseOut::Ok { documents, .. } => documents
            .iter()
            .map(|document| svg_document_to_wit(document).fingerprint)
            .collect(),
        RenderResponseOut::Err { .. } => panic!("expected the score to render"),
    }
}

#[test]
fn the_same_page_gets_the_same_fingerprint() {
    assert_eq!(fingerprints("1 2 3 4"), fingerprints("1 2 3 4"));
}

#[test]
fn a_changed_page_gets_a_new_fingerprint() {
    assert_ne!(fingerprints("1 2 3 4"), fingerprints("1 2 3 5"));
}
