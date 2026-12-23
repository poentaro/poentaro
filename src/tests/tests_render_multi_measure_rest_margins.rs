// ── A multi-measure rest's margins to the bar lines enclosing it (#400) ─────

use super::*;
use crate::renderer::new_types::SvgVariant;
use itertools::Itertools;

const REST_RUN: &str = "[a] 0 0 0 0\n\n[a] 0 0 0 0";
const NOTES: &str = "[a] 1_ 2_ 3_ 4_ 5_ 6_ 7_ 1'_";
const HELD_NOTE: &str = "[a] 1 - - -";
/// The default `notes` horizontal padding.
const EXPECTED_MARGIN: f32 = 4.0;

struct VerticalLine {
    x: f32,
    top: f32,
    bottom: f32,
}

#[derive(Debug)]
struct Margins {
    left: f32,
    right: f32,
}

fn attribute(tag: &str, name: &str) -> f32 {
    let marker = format!(" {name}=\"");
    let start = tag.find(&marker).expect("attribute") + marker.len();
    let length = tag[start..].find('"').expect("closing quote");
    tag[start..start + length].parse().expect("a number")
}

fn vertical_lines(svg: &str, variant: SvgVariant) -> Vec<VerticalLine> {
    let marker = format!("data-variant=\"{}\"", variant.as_str());
    svg.split('<')
        .filter(|tag| tag.starts_with("line ") && tag.contains(&marker))
        .filter(|tag| attribute(tag, "x1") == attribute(tag, "x2"))
        .map(|tag| VerticalLine {
            x: attribute(tag, "x1"),
            top: attribute(tag, "y1"),
            bottom: attribute(tag, "y2"),
        })
        .collect()
}

/// The space between each multi-measure rest's end ticks and the nearest
/// drawn bar line stroke on that side, in document order.
fn rest_margins(measures: &[&str]) -> Vec<Margins> {
    let source = format!(
        "metadata {{ max measures per system 8 }},\n\nparts [\"a\": notes],\n\nscore \"\"\"\n{}\n\"\"\",\n",
        measures.join("\n\n")
    );
    let svg = render_svgs_from_source(&source, "test.poentaro", &[])
        .unwrap()
        .svgs
        .concat();
    let bar_lines = vertical_lines(&svg, SvgVariant::BarLine);
    vertical_lines(&svg, SvgVariant::MultiMeasureRest)
        .iter()
        .tuples()
        .map(|(start, end)| {
            let middle = (start.top + start.bottom) / 2.0;
            let in_system = || {
                bar_lines
                    .iter()
                    .filter(|line| line.top <= middle && middle <= line.bottom)
                    .map(|line| line.x)
            };
            Margins {
                left: start.x
                    - in_system()
                        .filter(|x| *x < start.x)
                        .fold(f32::NEG_INFINITY, f32::max),
                right: in_system()
                    .filter(|x| *x > start.x)
                    .fold(f32::INFINITY, f32::min)
                    - end.x,
            }
        })
        .collect()
}

fn assert_even_margins(measures: &[&str], rest_count: usize) {
    let margins = rest_margins(measures);
    assert_eq!(margins.len(), rest_count, "{margins:?}");
    for margin in &margins {
        assert!(
            (margin.left - EXPECTED_MARGIN).abs() < 0.02
                && (margin.right - EXPECTED_MARGIN).abs() < 0.02,
            "expected {EXPECTED_MARGIN}pt on both sides: {margins:?}"
        );
    }
}

#[test]
fn margins_are_even_at_the_start_and_middle_of_a_system() {
    assert_even_margins(&[REST_RUN, NOTES, REST_RUN, HELD_NOTE, NOTES], 2);
}

#[test]
fn margins_are_even_at_the_end_of_a_system() {
    assert_even_margins(&[NOTES, HELD_NOTE, REST_RUN, "break\n[a] 1 2 3 4"], 1);
}

#[test]
fn margins_are_even_before_the_final_bar_line() {
    assert_even_margins(&[NOTES, REST_RUN], 1);
}

#[test]
fn margins_are_even_before_a_double_bar_line() {
    let double_bar_run = "[a] 0 0 0 0\n\nbarline=double\n[a] 0 0 0 0";
    assert_even_margins(&[NOTES, double_bar_run, REST_RUN, NOTES], 2);
}
