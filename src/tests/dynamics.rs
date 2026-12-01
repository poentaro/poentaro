use super::*;
use crate::renderer::new_types::{SvgDocument, SvgKind, SvgVariant};

const DEMO: &str = include_str!("../../demo/18-dynamics.poentaro");

fn outline_demo() -> String {
    DEMO.replace(
        ", bold: no, italic: no, underline: yes, font family: sans serif",
        "",
    )
}

fn render(source: &str) -> RenderDocumentOutput {
    render_documents_from_source_with_visibility(
        source,
        "dynamics.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap()
}

struct HairpinSide {
    start_x: f32,
    end_x: f32,
    start_y: f32,
    end_y: f32,
}

fn hairpin_sides(documents: &[SvgDocument]) -> Vec<HairpinSide> {
    documents
        .iter()
        .flat_map(|page| &page.elements)
        .filter_map(|element| match element.kind {
            SvgKind::Line { x2, y2, .. } if x2 > element.x && y2 != element.y => {
                Some(HairpinSide {
                    start_x: element.x,
                    end_x: x2,
                    start_y: element.y,
                    end_y: y2,
                })
            }
            _ => None,
        })
        .collect()
}

#[test]
fn dynamics_font_size_applies_to_level_markings_and_can_follow_row_height() {
    let source = outline_demo()
        .replace(
            "max measures per system 2",
            "max measures per system 2, row height 40",
        )
        .replace("font size 18, ", "");
    let level_size = |source: &str| {
        let output = render(source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let glyph = dynamic_glyphs::glyph("mf").unwrap();
        output
            .documents
            .iter()
            .flat_map(|page| &page.elements)
            .find_map(|element| match &element.kind {
                SvgKind::FilledOutline { path, scale } if *path == glyph.path => Some(*scale),
                _ => None,
            })
            .expect("the mf level is rendered")
    };
    assert_eq!(level_size(&source), 22.0);
    assert_eq!(level_size(&outline_demo()), 18.0);
    let legacy = source.replace("row height 40", "row height 40, dynamics font size 19");
    assert_eq!(level_size(&legacy), 19.0);
}

#[test]
fn svg_exports_all_six_italic_dynamics_as_outlines() {
    let source = outline_demo()
        .replace("!p 1 2", "!p 1 !mp 2")
        .replace("!f 5 !> 4", "!f 5 !> !ff 4");
    let output = render(&source);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let svg = serializer::serialize(&output.documents, None).concat();

    for level in ["pp", "p", "mp", "mf", "f", "ff"] {
        let glyph = dynamic_glyphs::glyph(level).unwrap();
        assert!(
            svg.contains(&format!(r#"<path d="{}""#, glyph.path)),
            "missing outline for {level}"
        );
    }
}

#[test]
fn a_hairpin_runs_across_barlines_and_continues_after_a_system_break() {
    let output = render(DEMO);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let sides = hairpin_sides(&output.documents);
    // One continuous crescendo on system one; the diminuendo is split over two systems.
    assert_eq!(sides.len(), 6);
    assert_eq!(sides[0].start_y, sides[1].start_y);
    assert!(sides[0].end_y < sides[1].end_y);
    assert!(sides[2].start_y < sides[3].start_y);
    assert_ne!(sides[2].end_y, sides[3].end_y);
    assert_eq!(sides[4].end_y, sides[5].end_y);
}

#[test]
fn hairpins_sharing_a_note_anchor_have_a_visible_gap() {
    let source = r#"
metadata { row height 20 },
parts ["Melody" [M]: notes],
score """
    [M] !< 3 4 5 6

    [M] 5 4 !end !> 2 1 !end
    """,
"#;
    let output = render(source);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let sides = hairpin_sides(&output.documents);
    assert_eq!(sides.len(), 4);
    let crescendo_top = &sides[0];
    let crescendo_bottom = &sides[1];
    let diminuendo_top = &sides[2];
    let diminuendo_bottom = &sides[3];
    assert_eq!(crescendo_top.start_y, crescendo_bottom.start_y);
    assert!(crescendo_top.end_y < crescendo_bottom.end_y);
    assert!(diminuendo_top.start_y < diminuendo_bottom.start_y);
    assert_eq!(diminuendo_top.end_y, diminuendo_bottom.end_y);
    assert!(diminuendo_top.start_x - crescendo_top.end_x > 1.0);
}

#[test]
fn a_trailing_hairpin_end_does_not_extend_or_break_a_slur() {
    let source = outline_demo()
        .replace("[M] !p 1 2 !< 3 4", "[M] !< (1 2 3 4 !end)")
        .replace("5 6 !end", "5 6");
    let baseline = source.replace("!< ", "").replace(" !end)", ")");
    let marked_score = compile(&source, "dynamics.poentaro", &[]).unwrap();
    let baseline_score = compile(&baseline, "dynamics.poentaro", &[]).unwrap();
    let marked = compiler::compile(&marked_score);
    let baseline = compiler::compile(&baseline_score);
    assert_eq!(marked.slur_spans, baseline.slur_spans);
    assert!(collect_measure_diagnostics(&marked_score).is_empty());
    assert_eq!(hairpin_sides(&render(&source).documents).len(), 6);
}

#[test]
fn an_unmatched_hairpin_marker_is_reported_without_hiding_the_score() {
    let source = DEMO.replace("!<", "");
    let output = render(&source);
    assert_eq!(output.diagnostics.len(), 1);
    assert!(output.diagnostics[0]
        .message()
        .contains("no matching hairpin"));
    assert_eq!(hairpin_sides(&output.documents).len(), 4);
}

#[test]
fn dynamics_style_controls_rendered_text_and_spacing() {
    use crate::compositor::types::{FontFamily, FontWeight};
    use crate::renderer::new_types::SvgElement;

    fn first_mark(source: &str) -> SvgElement {
        let output = render(source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        output
            .documents
            .into_iter()
            .flat_map(|page| page.elements)
            .find(
                |element| matches!(&element.kind, SvgKind::Text { content, .. } if content == "p"),
            )
            .expect("the p level is rendered")
    }

    let styled = first_mark(DEMO);
    assert!(matches!(
        styled.kind,
        SvgKind::Text {
            font: FontFamily::SansSerif,
            weight: FontWeight::Normal,
            italic: false,
            underline: true,
            ..
        }
    ));

    let without_padding =
        first_mark(&DEMO.replace("horizontal padding pt 3, vertical padding pt 2, ", ""));
    // Redistributing column widths can also move the glyph anchor slightly.
    assert!((styled.x - without_padding.x - 3.0).abs() < 0.1);
    assert!((styled.y - without_padding.y - 2.0).abs() < 0.01);
}

#[test]
fn breath_marks_clear_a_diminuendo_without_moving_marks_past_it() {
    let source = r#"
metadata { row height 20 },
parts ["Alto" [A]: notes],
score """
    [A] !> 1 - - -

    [A] 1 - !end !breath 2 !breath 1
    """,
"#;
    let output = render(source);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let sides = hairpin_sides(&output.documents);
    let marks: Vec<_> = output.documents[0]
        .elements
        .iter()
        .filter(|element| element.variant == Some(SvgVariant::Breath))
        .collect();
    let [overlapping, after] = marks[..] else {
        panic!("expected two breath marks");
    };
    let SvgKind::FilledOutline { scale, .. } = overlapping.kind else {
        panic!("expected a breath mark outline");
    };
    let upper = &sides[0];
    assert!(overlapping.x > upper.start_x && overlapping.x < upper.end_x);
    assert!(overlapping.y + scale < upper.start_y);
    assert!(after.x > upper.end_x);
    assert!(after.y < upper.end_y && after.y + scale > upper.end_y);
}
