//! Each system's part-label column is as narrow as its widest label allows,
//! joined labels included (see `part_label_width`).

use crate::compiler::compile;
use crate::compositor::types::FontFamily;
use crate::consolidator::consolidate;
use crate::font_metrics::{text_width_for_family, SYNTHETIC_BOLD_WIDTH_RATIO};
use crate::grid_layout::layout::layout;
use crate::grid_layout::types::Header;
use crate::grid_layout::PageLayout;
use crate::grouper::group;
use crate::parser::parse;
use crate::render_config::RenderConfig;
use itertools::Itertools;

const PARTS: &str = r#"parts ["Soprano" [S]: notes, "Alto" [A]: notes]"#;

/// Each system's part-label column width, top to bottom.
fn column_widths_pt(metadata: &str, parts: &str, score: &str) -> Vec<f32> {
    let source =
        format!("metadata {{ {metadata} }},\n\n{parts},\n\nscore \"\"\"\n{score}\n    \"\"\",\n");
    let document = parse(&source, "test", &[]).unwrap();
    let score = group(document).unwrap();
    let config = RenderConfig::from_metadata(&score.metadata);
    let output = layout(
        &consolidate(compile(&score)),
        &config,
        &Header {
            parts_list_columns: 4,
            ..Default::default()
        },
        PageLayout::A4,
        None,
    );
    let chunks = output
        .pages
        .iter()
        .flat_map(|page| &page.rows)
        .chunk_by(|row| row.label_width_pt);
    chunks.into_iter().filter_map(|(width, _)| width).collect()
}

/// The part-label column width of a score that fits one system.
#[track_caller]
fn column_width_pt(metadata: &str, parts: &str, score: &str) -> f32 {
    let widths = column_widths_pt(metadata, parts, score);
    assert_eq!(widths.len(), 1, "{widths:?}");
    widths[0]
}

/// The width of a column whose widest label is `label`: the label plus a
/// quarter of its font size on each side.
fn fitted_pt(label: &str, font_size: f32) -> f32 {
    text_width_for_family(FontFamily::SansSerif, label, font_size) + font_size / 2.0
}

#[track_caller]
fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.01,
        "{actual} is not {expected}"
    );
}

const APART: &str = "    [S] 1 2 3 4\n    [A] 5 6 7 1";
const UNISON: &str = "    [S] 1 2 3 4\n    [A] 1 2 3 4";

#[test]
fn fits_the_widest_single_label() {
    let parts = r#"parts ["Soprano" [S]: notes, "Alto" [Alto]: notes]"#;
    let score = "    [S] 1 2 3 4\n    [Alto] 5 6 7 1";
    assert_close(column_width_pt("", parts, score), fitted_pt("Alto", 12.0));
}

#[test]
fn widens_for_a_joined_label() {
    assert_close(column_width_pt("", PARTS, UNISON), fitted_pt("S A", 12.0));
}

#[test]
fn a_joined_label_widens_only_its_own_system() {
    let score = format!("{APART}\n\n{UNISON}");
    let widths = column_widths_pt("max measures per system 1", PARTS, &score);
    assert_eq!(widths.len(), 2);
    assert!(widths[0] < widths[1]);
    assert_close(widths[1], fitted_pt("S A", 12.0));
}

#[test]
fn ignores_parts_that_match_for_one_measure_but_keep_their_own_rows() {
    let score = format!("{UNISON}\n\n{APART}");
    assert!(column_width_pt("", PARTS, &score) < fitted_pt("S A", 12.0) - 1.0);
}

#[test]
fn follows_the_part_label_style() {
    assert_close(
        column_width_pt("part label style { font size 20 }", PARTS, UNISON),
        fitted_pt("S A", 20.0),
    );
    assert_close(
        column_width_pt("part label style { bold: yes }", PARTS, UNISON),
        (fitted_pt("S A", 12.0) - 6.0) * SYNTHETIC_BOLD_WIDTH_RATIO + 6.0,
    );
}

#[test]
fn takes_no_space_without_labels() {
    assert_close(
        column_width_pt("", r#"parts ["Soprano" [S]: notes]"#, "    [S] 0 0 0 0"),
        0.0,
    );
}
