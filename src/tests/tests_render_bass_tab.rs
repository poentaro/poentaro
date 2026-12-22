use super::*;
use itertools::Itertools;

/// Coordinates are written with one decimal, so two of them can be this far
/// off from an equal distance.
const ROUNDING: f32 = 0.21;

fn render(notes: &str) -> String {
    render_svgs_from_source_with_visibility(
        &format!(
            "parts [\"Bass\" [B]: notes],\n\nscore \"\"\"\n    time=4/4 key=E1 bpm=120\n    [B] {notes}\n    \"\"\",\n"
        ),
        "test.poentaro",
        &ResolvedPartVisibility::default(),
        &[],
        NoteLabels::BassTab,
    )
    .unwrap()
    .svgs
    .concat()
}

/// The start tags carrying `data-variant="{variant}"`, with any text content.
fn elements<'a>(svg: &'a str, variant: &str) -> Vec<&'a str> {
    let attribute = format!("data-variant=\"{variant}\"");
    svg.split('<')
        .filter(|element| element.contains(&attribute))
        .collect()
}

fn number(element: &str, name: &str) -> f32 {
    element
        .split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .and_then(|(value, _)| value.parse().ok())
        .unwrap()
}

fn heights(svg: &str, variant: &str, name: &str) -> Vec<f32> {
    elements(svg, variant)
        .into_iter()
        .map(|element| number(element, name))
        .collect()
}

#[test]
fn each_open_string_sits_at_its_own_height_evenly_spaced() {
    // E, A, D and G string, each open.
    let ys = heights(&render("1 4 7b 3b'"), "note-head", "y");
    let gaps = ys
        .iter()
        .tuple_windows()
        .map(|(low, high)| low - high)
        .collect_vec();
    assert_eq!(gaps.len(), 3);
    assert!(gaps
        .iter()
        .all(|gap| *gap > 0.0 && (gap - gaps[0]).abs() <= ROUNDING));
}

#[test]
fn a_dotted_line_runs_through_the_middle_of_the_frets_on_each_string() {
    // G, D, A and E string, each open.
    let svg = render("3b' 7b 4 1");
    let lines = svg
        .split('<')
        .filter(|element| element.contains("stroke-dasharray"))
        .map(|element| number(element, "y1"))
        .collect_vec();
    // Text is placed by a baseline a little below the middle of a digit, the
    // same little for every fret.
    let drops = heights(&svg, "note-head", "y")
        .into_iter()
        .zip(&lines)
        .map(|(fret, line)| fret - line)
        .collect_vec();
    assert_eq!(lines.len(), 4);
    assert!(drops.iter().all(|drop| (0.5..2.0).contains(drop)));
    assert!(drops.iter().all(|drop| (drop - drops[0]).abs() <= ROUNDING));
    // Behind the notes: written before them.
    assert!(svg.rfind("stroke-dasharray") < svg.find("data-variant=\"note-head\""));
}

#[test]
fn an_underline_sits_directly_under_its_own_fret_on_every_string() {
    // An eighth on each string: E, A, D and G.
    let svg = render("1_ 1 4_ 4 7b_ 3b'_");
    let frets = heights(&svg, "note-head", "y");
    let underlines = heights(&svg, "underline", "y1");
    let gaps = [0, 2, 4, 5]
        .iter()
        .zip(&underlines)
        .map(|(&fret, underline)| underline - frets[fret])
        .collect_vec();
    assert_eq!(underlines.len(), 4);
    assert!(gaps
        .iter()
        .all(|gap| *gap > 0.0 && (gap - gaps[0]).abs() <= ROUNDING));
}

#[test]
fn an_underline_is_shared_by_neighbours_on_a_string_and_breaks_between_strings() {
    let underlines = |notes: &str| elements(&render(notes), "underline").len();
    assert_eq!(underlines("1_ 1#_ 1 1 1"), 1);
    assert_eq!(underlines("1_ 3b'_ 1 1 1"), 2);
    // Two levels for the sixteenths, each broken once.
    assert_eq!(underlines("1= 1= 3b'= 3b'= 1 1 1"), 4);
}

#[test]
fn a_short_rest_is_underlined_below_its_rest_sign() {
    let svg = render("0_ 1_ 1 1 1");
    let frets = heights(&svg, "note-head", "y");
    let underlines = heights(&svg, "underline", "y1");
    assert_eq!(underlines.len(), 2);
    // The rest is centered on the four strings, above the open E string.
    assert!(underlines[0] < frets[0] && underlines[1] > frets[0]);
}

#[test]
fn a_dash_is_level_with_the_fret_it_extends() {
    // The dash is plain text, so it's found by what it reads.
    let dash_y = |svg: &str| {
        svg.split('<')
            .find(|element| element.starts_with("text") && element.ends_with(">\u{2014}"))
            .map(|element| number(element, "y"))
            .unwrap()
    };
    let drop = |svg: &str| dash_y(svg) - heights(svg, "note-head", "y")[0];
    let difference = drop(&render("1 - 1 1")) - drop(&render("3b' - 1 1"));
    assert!(difference.abs() <= ROUNDING);
}

#[test]
fn an_accent_is_over_the_top_string_whichever_string_is_played() {
    let low = render("1> 3b' 1 1");
    let high = render("1 3b'> 1 1");
    assert_eq!(
        heights(&low, "accent", "y1"),
        heights(&high, "accent", "y1")
    );
}

#[test]
fn a_rest_is_drawn_as_a_rest_sign_not_a_zero() {
    let rests = render("1 0 1 0");
    let rests = elements(&rests, "rest");
    assert_eq!(rests.len(), 2);
    assert!(
        rests.iter().all(|rest| rest.starts_with("path")),
        "{rests:?}"
    );
}

#[test]
fn a_pitch_off_the_neck_is_drawn_in_red() {
    let svg = render("1 1, 1 1");
    let unplayable = elements(&svg, "unplayable-note-head");
    assert_eq!(unplayable.len(), 1);
    assert!(unplayable[0].ends_with(">-12"), "{unplayable:?}");
    assert!(unplayable[0].contains("fill=\"#d32f2f\""));
}
