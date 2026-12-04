//! Edit the written lines of one part when its stream cannot safely be re-barred.

use itertools::Itertools;

use crate::desugar::parse_key_prefix;
use crate::parser::alternative_lines::with_alternative_lines;
use crate::parser::read_document;
use crate::parser::score::measure_group::collect_groups;

use super::apply::{refused, splice, SourceEdit};
use super::editable::ineligible;
use super::{PartStreamApplyResult, PartStreamError};

/// Locate content by key and occurrence without parsing or desugaring it.
fn written_lines(source: &str, abbreviation: &str) -> Result<Vec<(usize, usize)>, PartStreamError> {
    let read = read_document(source, &[]);
    let declarations = with_alternative_lines(read.declarations, &read.score.text);
    let part = declarations
        .iter()
        .find(|part| part.abbreviation == abbreviation)
        .ok_or_else(|| PartStreamError::UnknownPart {
            abbreviation: abbreviation.to_string(),
        })?;
    let (key, occurrence) = part
        .alternative_line
        .as_ref()
        .map_or((abbreviation, 0), |line| {
            (line.base.as_str(), line.number as usize - 1)
        });

    Ok(collect_groups(&read.score.text)
        .iter()
        .filter_map(|group| {
            group
                .iter()
                .filter_map(|(line, offset)| {
                    let (line_key, content) = parse_key_prefix(line)?;
                    let end = read.score.offset + offset + line.len();
                    (line_key == key).then_some((end - content.len(), end))
                })
                .nth(occurrence)
        })
        .collect())
}

/// One editable line for each occurrence of the part in the source.
pub fn extract_written_part_lines(
    source: &str,
    abbreviation: &str,
) -> Result<String, PartStreamError> {
    Ok(written_lines(source, abbreviation)?
        .into_iter()
        .map(|(start, end)| &source[start..end])
        .join("\n"))
}

/// Replace content in place, leaving the measure groups and other parts intact.
pub fn apply_written_part_lines(
    source: &str,
    abbreviation: &str,
    text: &str,
) -> PartStreamApplyResult {
    let lines = match written_lines(source, abbreviation) {
        Ok(lines) => lines,
        Err(error) => return refused(&error),
    };
    let replacements = text.split('\n').collect_vec();
    if lines.len() != replacements.len() && !(lines.is_empty() && text.is_empty()) {
        return refused(&ineligible("Keep one line for each written measure"));
    }
    let edits = lines
        .into_iter()
        .zip(replacements)
        .filter_map(|((start, end), replacement)| {
            let replacement = replacement.trim();
            (&source[start..end] != replacement).then(|| {
                let prefix = if start == end { " " } else { "" };
                SourceEdit::new(start, end, format!("{prefix}{replacement}"))
            })
        })
        .collect_vec();
    PartStreamApplyResult {
        changed_measure_count: edits.len(),
        source: Some(splice(source, edits)),
        diagnostics: Vec::new(),
        measure_starts: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_a_written_line_without_touching_other_parts_or_comments() {
        let source = r#"parts ["Lead" [L]: notes, "Other" [O]: notes],
score """
    [O] 0 0 0 0
    [L] broken // café

    [O] 1 2 3 4

    [L] 5 6 7 1
    """,
"#;
        assert_eq!(
            extract_written_part_lines(source, "L").unwrap(),
            "broken\n5 6 7 1"
        );
        let result = apply_written_part_lines(source, "L", "1 2 3 4\n5 6 7 1");
        assert_eq!(result.changed_measure_count, 1);
        assert_eq!(result.source.unwrap(), source.replace("broken", "1 2 3 4"));
        assert!(apply_written_part_lines(source, "L", "1 2 3 4")
            .source
            .is_none());
    }
    #[test]
    fn edits_only_the_requested_alternative_in_a_crlf_score() {
        let source = concat!(
            "parts [\"Lead\" [L]: notes],\r\n",
            "score \"\"\"\r\n",
            "    [L] 1 2 3 4\r\n",
            "    [L] broken // café\r\n",
            "    \"\"\",\r\n",
        );
        assert_eq!(extract_written_part_lines(source, "L.2").unwrap(), "broken");
        let result = apply_written_part_lines(source, "L.2", "5 6 7 1");
        assert_eq!(result.source.unwrap(), source.replace("broken", "5 6 7 1"));
    }
}
