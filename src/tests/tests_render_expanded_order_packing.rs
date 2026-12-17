use super::*;
use grid_layout::{ContinuousPage, PageLayout, SheetCuts};

const VERSE: &str = "[M] 1 2 3 4\n\n    [M] 5 6 5 3\n\n    [M] 2 - - -";
const CHORUS: &str = "[M] 5 5 6 6\n\n    [M] 5 4 3 2\n\n    [M] 1 - - -";

/// Verse and Chorus written once, played twice through `sequence`.
fn sequenced_source() -> String {
    format!(
        r#"parts ["Melody" [M]: notes],
sequence [Verse, Chorus, Verse, Chorus],
score """
    key=C4 bpm=120 time=4/4 label="Verse"
    {VERSE}

    label="Chorus"
    {CHORUS}
    """,
"#
    )
}

/// The same music written out in playing order.
fn written_out_source() -> String {
    format!(
        r#"parts ["Melody" [M]: notes],
score """
    key=C4 bpm=120 time=4/4 label="Verse"
    {VERSE}

    label="Chorus"
    {CHORUS}

    label="Verse"
    {VERSE}

    label="Chorus"
    {CHORUS}
    """,
"#
    )
}

fn svg(source: &str, score_order: ScoreOrder, page_layout: PageLayout) -> String {
    let documents = render_documents_from_source_with_visibility(
        source,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView {
            score_order,
            page_layout,
            ..RenderView::default()
        },
    )
    .unwrap()
    .documents;
    serializer::serialize(&documents, None).concat()
}

/// One `part-label` per system, since the score has a single part.
fn system_count(svg: &str) -> usize {
    svg.matches(r#"data-tag="part-label""#).count()
}

fn phone_width() -> PageLayout {
    PageLayout::Continuous(ContinuousPage {
        width_pt: 390.0,
        cuts: SheetCuts::PerSystem,
    })
}

#[test]
fn expanded_order_lays_out_like_the_music_written_out_in_order() {
    for page_layout in [PageLayout::A4, phone_width()] {
        let expanded = svg(&sequenced_source(), ScoreOrder::Expanded, page_layout);
        let written_out = svg(&written_out_source(), ScoreOrder::Written, page_layout);
        assert_eq!(system_count(&expanded), system_count(&written_out));
    }
}

#[test]
fn expanded_order_states_an_unchanged_key_only_once() {
    let expanded = svg(&sequenced_source(), ScoreOrder::Expanded, phone_width());
    assert_eq!(expanded.matches("1=C").count(), 1);
}
