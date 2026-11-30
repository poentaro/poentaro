use super::*;
use crate::compiler::types::BarLineKind;
use crate::grid_layout::types::{GridContent, GridPage};

/// Lays `input` out on pages of `page_height_pt` and returns every bar line's
/// kind in page/row/element order.
fn bar_line_kinds_by_page(input: &str, page_height_pt: f32) -> Vec<Vec<BarLineKind>> {
    let score = compile(input, "test", &[]).unwrap();
    let config = render_config::RenderConfig::from_metadata(&score.metadata);
    let compile_result = consolidator::consolidate(compiler::compile(&score));
    let pages: Vec<GridPage> = grid_layout::layout(
        &compile_result,
        &config,
        &grid_layout::types::Header {
            parts_list_columns: 3,
            ..Default::default()
        },
        grid_layout::PageLayout::Paged(grid_layout::PageSize {
            width_pt: 595.0,
            height_pt: page_height_pt,
        }),
        None,
    )
    .pages;
    pages
        .iter()
        .map(|page| {
            page.rows
                .iter()
                .flat_map(|row| &row.elements)
                .filter_map(|e| match e.content {
                    GridContent::BarLine { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

const MULTI_SYSTEM_INPUT: &str = r#"metadata { max measures per system 2 },

parts ["a": notes],

score """
    [a] 1 2 3 4

    [a] 5 6 7 1

    [a] 1 2 3 4

    [a] 5 6 7 1

    [a] 1 2 3 4
    """,
"#;

#[test]
fn only_the_score_closing_bar_line_is_final() {
    let kinds: Vec<BarLineKind> = bar_line_kinds_by_page(MULTI_SYSTEM_INPUT, 842.0)
        .into_iter()
        .flatten()
        .collect();
    let final_count = kinds.iter().filter(|k| **k == BarLineKind::Final).count();
    assert_eq!(
        final_count, 1,
        "expected exactly one final bar line: {kinds:?}"
    );
    assert_eq!(kinds.last(), Some(&BarLineKind::Final));
}

#[test]
fn final_bar_line_is_only_on_the_last_page() {
    let pages = bar_line_kinds_by_page(MULTI_SYSTEM_INPUT, 200.0);
    assert!(
        pages.len() >= 2,
        "fixture should span several pages, got {}",
        pages.len()
    );
    let (last, earlier) = pages.split_last().unwrap();
    assert!(
        earlier.iter().flatten().all(|k| *k == BarLineKind::Single),
        "no page before the last should have a final bar line: {earlier:?}"
    );
    assert_eq!(last.last(), Some(&BarLineKind::Final));
}

fn score_with(body: &str) -> String {
    format!("metadata {{ max measures per system 4 }},\n\nparts [\"a\": notes],\n\nscore \"\"\"\n{body}\n\"\"\",\n")
}

fn bar_line_kinds(body: &str) -> Vec<BarLineKind> {
    bar_line_kinds_by_page(&score_with(body), 842.0)
        .into_iter()
        .flatten()
        .collect()
}

#[test]
fn barline_double_closes_its_own_measure() {
    let kinds =
        bar_line_kinds("[a] 1 2 3 4\n\nbarline=double\n[a] 5 6 7 1\n\nlabel=\"B\"\n[a] 1 2 3 4");
    // Leading bar, then one closing bar per measure.
    assert_eq!(
        kinds,
        vec![
            BarLineKind::Single,
            BarLineKind::Single,
            BarLineKind::Double,
            BarLineKind::Final,
        ]
    );
}

#[test]
fn barline_final_can_end_a_measure_before_the_last() {
    let kinds = bar_line_kinds("barline=final\n[a] 1 2 3 4\n\n[a] 5 6 7 1");
    assert_eq!(
        kinds,
        vec![BarLineKind::Single, BarLineKind::Final, BarLineKind::Final]
    );
}

#[test]
fn barline_double_on_the_last_measure_replaces_the_final_bar() {
    let kinds = bar_line_kinds("[a] 1 2 3 4\n\nbarline=double\n[a] 5 6 7 1");
    assert_eq!(kinds.last(), Some(&BarLineKind::Double));
    assert!(!kinds.contains(&BarLineKind::Final), "{kinds:?}");
}

#[test]
fn barline_stays_where_written_inside_a_multi_measure_rest() {
    let kinds = bar_line_kinds(
        "[a] 0 0 0 0\n\nbarline=double\n[a] 0 0 0 0\n\n[a] 0 0 0 0\n\n[a] 0 0 0 0\n\n[a] 1 2 3 4",
    );
    // Two collapsed rests (bars 1–2 and 3–4), split at the double bar.
    assert_eq!(
        kinds,
        vec![
            BarLineKind::Single,
            BarLineKind::Double,
            BarLineKind::Single,
            BarLineKind::Final,
        ]
    );
}

#[test]
fn invalid_barline_value_is_an_error() {
    let score = compile(&score_with("barline=triple\n[a] 1 2 3 4"), "test", &[]).unwrap();
    let messages: Vec<String> = score
        .measures
        .iter()
        .flat_map(|measure| &measure.diagnostics)
        .map(|d| d.message())
        .collect();
    assert!(
        messages.iter().any(|m| m.contains("invalid barline")),
        "{messages:?}"
    );
}
