//! Reads a score written as an anyx config file (`crates/poentaro-config`)
//! into the same [`ReadDocument`] as a `.poentaro` file. A trial: only the
//! tests use it, to compare the two readers.

mod metadata;
mod parts;
mod preset;
mod sequence;

use crate::ast::parsed::ParsedMetadata;
use crate::error::{RecoverableError, Span};
use crate::parser::anyx::{empty_score, score_text_at};
use crate::parser::{preset_parser::ParsedPresets, ReadDocument};
use poentaro_config::{Place, Problem, Score, Written};

fn read(source: &str) -> ReadDocument {
    match poentaro_config::read(source) {
        Ok(score) => read_score(&score, source),
        Err(problems) => unread(&problems),
    }
}

fn read_score(score: &Score, source: &str) -> ReadDocument {
    let (metadata, metadata_parse_errors) = metadata::read_metadata(&score.metadata);
    let (declarations, parts_parse_errors) =
        parts::read_parts(&score.parts, Span::new(0, source.len()));
    let presets = preset::read_presets(&score.presets, &declarations);
    let (sequence, sequence_parse_errors) = sequence::read_sequence(&score.sequence);
    ReadDocument {
        metadata,
        metadata_parse_errors,
        declarations,
        parts_parse_errors,
        section_structure_errors: Vec::new(),
        score: score.score.place.map_or_else(empty_score, |place| {
            score_text_at(span(place.content), source)
        }),
        presets,
        sequence,
        sequence_parse_errors,
    }
}

/// A file with a problem has no value, so none of it is read.
fn unread(problems: &[Problem]) -> ReadDocument {
    ReadDocument {
        metadata: ParsedMetadata::default(),
        metadata_parse_errors: Vec::new(),
        declarations: Vec::new(),
        parts_parse_errors: Vec::new(),
        section_structure_errors: problems
            .iter()
            .map(|problem| {
                let at = Span::new(problem.span.start, problem.span.end);
                RecoverableError::anyx_invalid(at, problem.message.clone())
            })
            .collect(),
        score: empty_score(),
        presets: ParsedPresets {
            presets: Vec::new(),
            diagnostics: Vec::new(),
        },
        sequence: None,
        sequence_parse_errors: Vec::new(),
    }
}

fn span(span: poentaro_config::Span) -> Span {
    Span::new(span.start, span.end)
}

/// Where all of `written` is; nowhere for a default.
fn whole<T>(written: &Written<T>) -> Span {
    at(written.place, |place| place.whole)
}

/// Where a text is, inside its quotes.
fn content<T>(written: &Written<T>) -> Span {
    at(written.place, |place| place.content)
}

fn at(place: Option<Place>, part: impl Fn(Place) -> poentaro_config::Span) -> Span {
    place.map_or(Span::new(0, 0), |place| span(part(place)))
}

/// `written`'s value, unless it is left out. Only for a default no value stands
/// for, such as a title's: the file may write `""` for an empty one.
fn unless_left_out<T: Clone>(written: &Written<T>) -> Option<T> {
    written.place.map(|_| written.value.clone())
}

/// A text, unless it is `""`, which leaves a setting unset.
fn set_text(text: &Written<String>) -> Option<String> {
    (!text.is_empty()).then(|| text.value.clone())
}

/// A number the schema allows that Poentaro's type for it can't hold.
fn fitting<From: Copy + std::fmt::Display, To: TryFrom<From>>(
    number: &Written<From>,
    errors: &mut Vec<RecoverableError>,
) -> Option<To> {
    let fitting = To::try_from(number.value).ok();
    if fitting.is_none() {
        errors.push(RecoverableError::anyx_invalid(
            whole(number),
            format!("{} is out of range", number.value),
        ));
    }
    fitting
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod compare_tests;
