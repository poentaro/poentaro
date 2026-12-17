//! Every score in the repository, read as a `.poentaro` file and as the config
//! file it converts to, is the same document, and its notes are where the
//! config file writes them.

use std::path::{Path, PathBuf};

use super::read;
use crate::ast::parsed::ParsedDocument;
use crate::parser::{parse, parse_score};

#[test]
fn every_score_reads_the_same_as_a_config() {
    let scores = scores();
    assert!(scores.len() >= 30, "{scores:?}");
    let broken: Vec<String> = scores
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let source = std::fs::read_to_string(&path).unwrap();
            let config = converted(&name, &source);
            match poentaro_config::read(&config) {
                Ok(_) => {
                    compare(&name, &source);
                    None
                }
                Err(_) => Some(name),
            }
        })
        .collect();
    assert_eq!(broken, [BROKEN_SCORE]);
}

/// A part of this score could not be converted from the old syntax, and two
/// parts follow it, which both readers report. The `.poentaro` reader still
/// reads the rest; a config file with a problem has no value at all.
#[test]
fn a_mistake_hides_the_rest_of_a_config() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(BROKEN_SCORE);
    let source = std::fs::read_to_string(path).unwrap();
    let before = parse(&source, BROKEN_SCORE, &[]);
    let before = before.unwrap_or_else(|_| panic!("{BROKEN_SCORE} doesn't parse"));
    assert!(!before.parts_parse_errors.is_empty());
    assert!(!before.declarations.is_empty());

    let after = read(&converted(BROKEN_SCORE, &source));
    assert_eq!(after.section_structure_errors.len(), 2);
    assert!(after.declarations.is_empty());
}

const BROKEN_SCORE: &str = "彌勒淨土鄉.poentaro";

/// What no score in the repository uses.
#[test]
fn every_setting_reads_the_same_as_a_config() {
    compare("settings", SETTINGS);
}

#[test]
fn a_comment_stays_with_what_it_is_about() {
    let source = "## The hymn.
metadata {
  ## As printed.
  title \"Hymn\", ## not the subtitle
  ## None yet.
},
parts [\"Soprano\" [S]: notes], ## sung
score \"\"\"
  [S] 1 2 3 4 // in the score
\"\"\",
## The end.
";
    assert_eq!(
        poentaro_config::convert(source).unwrap(),
        "## The hymn.
metadata {
    ## As printed.
    ## not the subtitle
    title \"Hymn\",
    ## None yet.
},
## sung
parts [\"Soprano\" as \"S\" \u{207d}notes],
score \"\"\"
      [S] 1 2 3 4 // in the score
    \"\"\",
## The end.
"
    );
}

fn scores() -> Vec<PathBuf> {
    ["", "demo", "fixtures", "scores"]
        .into_iter()
        .flat_map(|folder| {
            std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).unwrap()
        })
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "poentaro")
        })
        .collect()
}

fn compare(name: &str, source: &str) {
    let config = converted(name, source);
    let before = parse(source, name, &[]).unwrap_or_else(|_| panic!("{name} doesn't parse"));
    let after = parse_score(read(&config), name)
        .unwrap_or_else(|_| panic!("{name} doesn't parse as a config"));
    assert_same(name, &outline(&before), &outline(&after));
    // The score's text is the same, so each note is the same text in both.
    assert_same(
        name,
        &located(&format!("{:#?}", before.tracks), source),
        &located(&format!("{:#?}", after.tracks), &config),
    );
}

fn converted(name: &str, source: &str) -> String {
    poentaro_config::convert(source).unwrap_or_else(|error| panic!("{name}: {:?}", error.problems))
}

fn assert_same(name: &str, before: &str, after: &str) {
    if before == after {
        return;
    }
    let difference = before
        .lines()
        .zip(after.lines())
        .enumerate()
        .find(|(_, (before, after))| before != after);
    let start = difference.map_or(0, |(line, _)| line.saturating_sub(8));
    let around = before.lines().skip(start).take(9).collect::<Vec<_>>();
    panic!("{name}: {difference:#?} after {around:#?}");
}

/// Everything in `document`, without where it is.
fn outline(document: &ParsedDocument) -> String {
    replace_spans(&format!("{document:#?}"), |_, _| String::new())
}

/// `debug` with each span as the text of `source` it covers.
fn located(debug: &str, source: &str) -> String {
    replace_spans(debug, |start, end| {
        source.get(start..end).unwrap_or_default().to_owned()
    })
}

/// Debug output writes a span as `Span {`, `start: 1,`, `end: 2,` and `}`,
/// and where measures start and end as a list of numbers.
fn replace_spans(debug: &str, text: impl Fn(usize, usize) -> String) -> String {
    let number = |line: &str| -> usize {
        line.trim()
            .trim_end_matches(',')
            .split(": ")
            .nth(1)
            .unwrap()
            .parse()
            .unwrap()
    };
    let mut lines = debug.lines();
    let mut replaced = String::new();
    while let Some(line) = lines.next() {
        replaced.push_str(line);
        if line.ends_with("Span {") {
            let start = number(lines.next().unwrap());
            let end = number(lines.next().unwrap());
            replaced.push_str(&text(start, end));
        }
        replaced.push('\n');
        if line.ends_with("measure_starts: [") || line.ends_with("measure_ends: [") {
            for line in lines.by_ref().take_while(|line| line.trim() != "],") {
                let start = line.trim().trim_end_matches(',').parse().unwrap();
                replaced.push_str(&text(start, start + 1));
                replaced.push('\n');
            }
        }
    }
    replaced
}

const SETTINGS: &str = r#"
metadata {
  title "One", title "Two \"quoted\"", subtitle "Sub", author "Someone",
  lyrics style { font size 14, horizontal padding pt 2, vertical padding pt 0, bold: yes,
    italic: no, underline: yes, font family: sans serif },
  title style { font size 20 }, title style { bold: no, font family: monospace },
  row height 20, max measures per system 4, note number width 9, parts list columns 2,
  part label width pt 40, page margin pt 30, dynamics font size 11,
  merge duplicate measures across parts: no, hide resting parts: yes, show pinyin: no,
  hide system dividers: yes, directive row offset (0, -4),
},
parts [
  "Soprano" [S]: notes { instrument: soprano, range: C4 to G5, volume: 70 %, octave: -1 },
  "Alto" [A1 & T]: follow [S] { octave: 0 },
  "Tenor" ["T 1"]: follow [S] { instrument: violin },
  "Bass" [B]: notes { sound: chimera bass, range: "F#2" to Bb4 },
  "Words" [w]: lyrics [S, "T 1", B],
  "More words" [x]: lyrics [A1 & T],
  "Drum" [D]: percussion { sound 38 },
  "Piano": chords { sound 0 },
],
sequence [
  Verse two,
  Verse WITH [w] 2,
  "Last chorus" WITH ([w] 2, [x] 1) WITHOUT [A1 & T],
  Verse WITH [w] 2 ONLY [S, w] SET { label "Again", tempo "rit:80/8", key "Bb4", barline: double },
  Verse ONLY [S],
  Verse WITHOUT [],
  Verse SET { annotation "Slower", bpm 60, key: - 2, barline: final, break: yes,
    merge duplicate measures across parts: yes, hide resting parts: no },
  Verse SET { break: no, barline: single, key: + 3 },
],
preset "Altos" {
  visible parts [A1 & T, w], soloed parts [S], notation: jianpu, hide resting parts: no,
  notes style { font size 12 },
},
score """
  label="Verse"
  [S] 1 2 3 4
""",
"#;
