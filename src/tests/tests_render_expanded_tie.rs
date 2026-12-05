use super::*;
use renderer::new_types::{SvgElement, SvgKind, SvgVariant};

fn tie_arc_count(elements: &[SvgElement]) -> usize {
    elements
        .iter()
        .map(|element| match &element.kind {
            SvgKind::Group { children, .. } => tie_arc_count(children),
            _ => usize::from(element.variant == Some(SvgVariant::TieOrSlur)),
        })
        .sum()
}

#[test]
fn expanded_order_draws_a_tie_into_the_next_section_on_both_systems() {
    // Expanded order starts each section on a new system, so the tie from
    // the second Chorus's last note into Interlude's first note crosses a
    // system break and is drawn as two half arcs (issue #311). The first
    // Chorus jumps back to Chorus's start, which its tie doesn't continue
    // into, so that one draws no arc.
    let source = r#"
metadata { title "Tie into the next section" },
parts ["Sing" [s]: notes],
sequence [Chorus, Chorus, Interlude],
score """
    label="Chorus"
    [s] 5 4 3 1~

    label="Interlude"
    [s] 1 - - -
    """,
"#;
    let documents = render_documents_from_source_with_visibility(
        source,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView {
            score_order: ScoreOrder::Expanded,
            ..RenderView::default()
        },
    )
    .unwrap()
    .documents;
    let arcs: usize = documents
        .iter()
        .map(|page| tie_arc_count(&page.elements))
        .sum();
    assert_eq!(arcs, 2);
}
