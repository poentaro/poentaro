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
fn a_measure_wider_than_the_screen_widens_its_page_instead_of_being_cut_off() {
    let narrow = pages(&source(3, 1), screen(120.0, 2000.0));
    assert!(
        narrow.iter().all(|page| page.width_pt > 120.0),
        "{:?}",
        narrow.iter().map(|page| page.width_pt).collect_vec()
    );
    let roomy = pages(&source(3, 1), screen(2000.0, 2000.0));
    assert!(roomy.iter().all(|page| page.width_pt == 2000.0));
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

/// Three labelled sections of `measures_each` dense measures.
fn sectioned_source(measures_each: usize) -> String {
    let section = |label: &str| {
        std::iter::once(format!("label=\"{label}\"\n{}", measure_line(1)))
            .chain(std::iter::repeat_n(measure_line(1), measures_each - 1))
            .join("\n\n")
    };
    format!(
        "parts [\"S1\" [S1]: notes],\n\nscore \"\"\"\n{}\n\"\"\",\n",
        ["Intro", "Verse", "Outro"].map(section).join("\n\n")
    )
}

/// Each page's sections, as one line per page.
fn captions(source: &str, page_layout: PageLayout) -> Vec<String> {
    pages(source, page_layout)
        .into_iter()
        .map(|page| {
            page.sections
                .iter()
                .map(|section| &section.text)
                .join(" · ")
        })
        .collect()
}

#[test]
fn a_page_marks_the_sections_that_start_on_it() {
    let documents = pages(&sectioned_source(40), screen(400.0, 300.0));
    let starts = |page: &renderer::new_types::SvgDocument| {
        page.sections
            .iter()
            .filter(|section| section.starts_on_page)
            .map(|section| section.text.clone())
            .collect_vec()
    };
    assert_eq!(starts(&documents[0]), vec!["Intro…"]);
    let verse_page = documents
        .iter()
        .find(|page| {
            page.sections
                .iter()
                .any(|section| section.text.starts_with("Verse"))
        })
        .unwrap();
    assert_eq!(
        starts(verse_page).first().map(|text| &text[..5]),
        Some("Verse")
    );
    assert!(verse_page
        .sections
        .iter()
        .any(|section| !section.starts_on_page));
}

#[test]
fn each_screen_page_names_its_sections_with_ellipses_for_the_rest() {
    let captions = captions(&sectioned_source(40), screen(400.0, 300.0));
    assert_eq!(captions.first().map(String::as_str), Some("Intro…"));
    assert!(captions.contains(&"…Intro…".to_owned()), "{captions:?}");
    assert!(
        captions
            .iter()
            .any(|caption| caption.starts_with("…Intro · Verse")),
        "{captions:?}"
    );
    assert_eq!(captions.last().map(String::as_str), Some("…Outro"));
}

#[test]
fn a_section_that_starts_and_ends_on_one_page_has_no_ellipsis() {
    let captions = captions(&sectioned_source(1), screen(400.0, 2000.0));
    assert_eq!(captions, vec!["Intro · Verse · Outro".to_owned()]);
}

#[test]
fn a_section_the_sequence_repeats_is_numbered_by_occurrence() {
    let source = format!(
        "parts [\"S1\" [S1]: notes],\n\nsequence [Verse, Chorus, Verse, Chorus],\n\nscore \"\"\"\nlabel=\"Verse\"\n{}\n\nlabel=\"Chorus\"\n{}\n\"\"\",\n",
        measure_line(1),
        measure_line(1)
    );
    let documents = render_documents_from_source_with_visibility(
        &source,
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView {
            note_labels: NoteLabels::Degrees,
            page_layout: screen(400.0, 2000.0),
            score_order: ScoreOrder::Expanded,
        },
    )
    .unwrap()
    .documents;
    let caption = documents[0]
        .sections
        .iter()
        .map(|section| &section.text)
        .join(" · ");
    assert_eq!(
        caption,
        "Verse\u{2060}₁ · Chorus\u{2060}₁ · Verse\u{2060}₂ · Chorus\u{2060}₂"
    );
}

#[test]
fn the_sequence_picker_numbers_a_repeated_section_like_the_page_turns() {
    let source = format!(
        "parts [\"S1\" [S1]: notes],\n\nsequence [Verse, Chorus, Verse WITHOUT [S1]],\n\nscore \"\"\"\nlabel=\"Verse\"\n{}\n\nlabel=\"Chorus\"\n{}\n\"\"\",\n",
        measure_line(1),
        measure_line(1)
    );
    let sequence = list_measure_spans_from_source(&source, "test.poentaro")
        .unwrap()
        .sequence
        .unwrap();
    let labels = crate::occurrence::numbered_sequence_labels(&sequence);
    assert_eq!(labels[0], "Verse\u{2060}₁");
    assert_eq!(labels[1], "Chorus");
    assert!(labels[2].starts_with("Verse\u{2060}₂"), "{labels:?}");
}
