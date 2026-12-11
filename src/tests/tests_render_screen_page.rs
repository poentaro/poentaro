// ── `PageLayout::Screen`: the preview's Screen view ─────────────────────────

use super::*;
use grid_layout::{PageLayout, ScreenPage};
use itertools::Itertools;

/// Part `n`'s line of a dense measure. Each part gets its own notes, so
/// parts in unison don't merge onto one line.
fn measure_line(n: usize) -> String {
    let notes = (0..8).map(|i| format!("{}_", (i + n) % 7 + 1)).join(" ");
    format!("[S{n}] {notes}")
}

/// A titled score of `measure_count` dense measures in `part_count` parts.
fn source(measure_count: usize, part_count: usize) -> String {
    let parts = (1..=part_count)
        .map(|n| format!("\"S{n}\" [S{n}]: notes"))
        .join(", ");
    let measure = (1..=part_count).map(measure_line).join("\n");
    format!(
        "metadata {{ title \"Screen View\" }},\n\nparts [{parts}],\n\nscore \"\"\"\n{}\n\"\"\",\n",
        std::iter::repeat_n(measure, measure_count).join("\n\n")
    )
}

fn pages(source: &str, page_layout: PageLayout) -> Vec<renderer::new_types::SvgDocument> {
    render_documents_from_source_with_visibility(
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
    .unwrap()
    .documents
}

fn screen(width_pt: f32, height_pt: f32) -> PageLayout {
    PageLayout::Screen(ScreenPage {
        width_pt,
        height_pt,
    })
}

#[test]
fn a_screen_page_is_as_wide_and_tall_as_the_preview() {
    let documents = pages(&source(120, 1), screen(400.0, 600.0));
    assert!(documents.len() > 1, "pages: {}", documents.len());
    for page in &documents {
        assert_eq!(page.width_pt, 400.0);
        assert_eq!(page.height_pt, 600.0);
    }
}

#[test]
fn a_taller_screen_fits_the_score_on_fewer_pages() {
    let short = pages(&source(120, 1), screen(400.0, 400.0)).len();
    let tall = pages(&source(120, 1), screen(400.0, 1200.0)).len();
    assert!(tall < short, "tall: {tall}, short: {short}");
}

#[test]
fn a_screen_page_has_no_page_number() {
    let documents = pages(&source(120, 1), screen(400.0, 600.0));
    let svgs = serializer::serialize(&documents, None);
    let last = documents.len();
    assert!(
        svgs.iter().all(|svg| !svg.contains(&format!(" / {last}<"))),
        "{}",
        svgs[0]
    );
}

#[test]
fn a_system_taller_than_the_screen_gets_a_page_as_tall_as_itself() {
    let documents = pages(&source(4, 12), screen(400.0, 200.0));
    assert!(
        documents.iter().any(|page| page.height_pt > 200.0),
        "heights: {:?}",
        documents.iter().map(|page| page.height_pt).collect_vec()
    );
}

#[test]
fn only_the_first_screen_page_shows_the_title() {
    let documents = pages(&source(120, 1), screen(400.0, 600.0));
    let svgs = serializer::serialize(&documents, None);
    assert!(svgs[0].contains(">Screen View<"), "{}", svgs[0]);
    assert!(
        svgs[1..].iter().all(|svg| !svg.contains(">Screen View<")),
        "{}",
        svgs[1]
    );
}

#[test]
fn a4_pages_after_the_first_keep_the_running_title() {
    let svgs = serializer::serialize(&pages(&source(120, 1), PageLayout::A4), None);
    assert!(svgs[1].contains(">Screen View<"), "{}", svgs[1]);
}
