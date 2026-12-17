// ── `PageLayout::Continuous`: one endless sheet, cut per system ─────────────

use super::*;
use grid_layout::{ContinuousPage, PageLayout, SheetCuts};
use itertools::Itertools;

const MEASURE: &str = "[S] 1_ 2_ 3_ 4_ 5_ 6_ 7_ 1'_";

/// A titled score of `measure_count` dense measures: long enough to fill
/// several A4 pages.
fn source(measure_count: usize) -> String {
    format!(
        "metadata {{ title \"Max View\" }},\n\nparts [\"S\" : notes],\n\nscore \"\"\"\n{}\n\"\"\",\n",
        std::iter::repeat_n(MEASURE, measure_count).join("\n\n")
    )
}

fn render(page_layout: PageLayout) -> Vec<String> {
    render_source(&source(120), page_layout)
}

fn render_source(source: &str, page_layout: PageLayout) -> Vec<String> {
    let output = render_documents_from_source_with_visibility(
        source,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView {
            note_labels: NoteLabels::Degrees,
            page_layout,
            ..RenderView::default()
        },
    )
    .unwrap();
    serializer::serialize(&output.documents, None)
}

fn continuous(width_pt: f32) -> PageLayout {
    PageLayout::Continuous(ContinuousPage {
        width_pt,
        cuts: SheetCuts::PerSystem,
    })
}

/// One `part-label` per system, since the score has a single part.
fn system_count(svgs: &[String]) -> usize {
    svgs.concat().matches(r#"data-tag="part-label""#).count()
}

#[test]
fn a_continuous_layout_gives_every_system_its_own_page() {
    let svgs = render(continuous(595.0));
    assert!(svgs.len() > 1);
    assert!(svgs
        .iter()
        .all(|svg| system_count(std::slice::from_ref(svg)) == 1));
}

#[test]
fn an_uncut_sheet_is_one_page_with_the_same_systems() {
    let svgs = render(PageLayout::Continuous(ContinuousPage {
        width_pt: 595.0,
        cuts: SheetCuts::Uncut,
    }));
    assert_eq!(svgs.len(), 1);
    assert_eq!(system_count(&svgs), render(continuous(595.0)).len());
}

#[test]
fn only_the_first_continuous_page_carries_the_title() {
    let svgs = render(continuous(595.0));
    assert!(svgs[0].contains("Max View"));
    assert!(svgs.iter().skip(1).all(|svg| !svg.contains("Max View")));
}

#[test]
fn editing_one_system_leaves_the_other_continuous_pages_alone() {
    let before = source(120);
    let last_measure = before.rfind("[S] 1_").unwrap();
    let mut after = before.clone();
    after.replace_range(
        last_measure..,
        &before[last_measure..].replacen("1_", "2_", 1),
    );
    let before = render_source(&before, continuous(595.0));
    let after = render_source(&after, continuous(595.0));
    assert_eq!(before.len(), after.len());
    let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    assert_eq!(changed, 1);
}

#[test]
fn a_continuous_page_has_no_page_number() {
    let svgs = render(continuous(595.0));
    assert!(!svgs[0].contains(">1 / 1<"), "{}", svgs[0]);
}

#[test]
fn a_narrower_continuous_page_wraps_into_more_systems() {
    let wide = render(continuous(800.0));
    let narrow = render(continuous(300.0));
    assert!(
        system_count(&narrow) > system_count(&wide),
        "narrow: {}, wide: {}",
        system_count(&narrow),
        system_count(&wide)
    );
}

#[test]
fn a_continuous_page_is_as_wide_as_asked_and_as_tall_as_its_system() {
    let output = render_documents_from_source_with_visibility(
        &source(120),
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView {
            note_labels: NoteLabels::Degrees,
            page_layout: continuous(400.0),
            ..RenderView::default()
        },
    )
    .unwrap();
    for page in &output.documents {
        assert_eq!(page.width_pt, 400.0);
        assert!(page.height_pt < 200.0, "height: {}", page.height_pt);
    }
}
