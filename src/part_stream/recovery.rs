//! Edit the written lines of one part when its stream cannot safely be re-barred.

use std::ops::Range;

use itertools::Itertools;

use crate::desugar::parse_key_prefix;
use crate::parser::alternative_lines::with_alternative_lines;
use crate::parser::read_document;
use crate::parser::score::measure_group::collect_groups;

use super::apply::{refused, splice, SourceEdit};
use super::editable::ineligible;
use super::{PartStreamApplyResult, PartStreamError};

/// Locate content by key and occurrence without parsing or desugaring it.
fn written_lines(source: &str, abbreviation: &str) -> Result<Vec<Range<usize>>, PartStreamError> {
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
                    (line_key == key).then_some(end - content.len()..end)
                })
                .nth(occurrence)
        })
        .collect())
}

/// One editable line for each occurrence of the part in the source.
pub fn extract_written_part_lines(
    source: &str,
    abbreviation: &str,
) -> Result<Vec<String>, PartStreamError> {
    Ok(written_lines(source, abbreviation)?
        .into_iter()
        .map(|range| source[range].to_owned())
        .collect())
}

/// Replace content in place, leaving the measure groups and other parts intact.
pub fn apply_written_part_lines(
    source: &str,
    abbreviation: &str,
    replacements: &[String],
) -> PartStreamApplyResult {
    let lines = match written_lines(source, abbreviation) {
        Ok(lines) => lines,
        Err(error) => return refused(&error),
    };
    if lines.len() != replacements.len() {
        return refused(&ineligible("Written measure count changed"));
    }
    let edits = lines
        .into_iter()
        .zip(replacements)
        .filter_map(|(range, replacement)| {
            let replacement = replacement
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .join(" ");
            (source[range.clone()] != replacement).then(|| {
                let prefix = if range.is_empty() { " " } else { "" };
                SourceEdit::new(range.start, range.end, format!("{prefix}{replacement}"))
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
#[path = "recovery_tests.rs"]
mod tests;
