//! Writes a `.poentaro` document as a config file that says the same. Its
//! comments and its score's text are kept as they are.

mod metadata;
mod parts;
mod presets;
mod sequence;
mod text;

use itertools::Itertools;

use crate::comments::Comments;
use crate::Problem;
use poentaro_grammar::{parse_document, DecodeError, Document};

/// What in a document has no form in a config file, such as a mistake. None
/// of the document is converted then.
#[derive(Clone, Debug, PartialEq)]
pub struct NotConverted {
    pub problems: Vec<Problem>,
}

/// `source`, a `.poentaro` document, as a config file.
pub fn convert(source: &str) -> Result<String, NotConverted> {
    let parsed = parse_document(source);
    let mut converter = Converter {
        source,
        comments: Comments::of(source),
        problems: parsed
            .syntax_errors
            .iter()
            .map(|error| problem(error.span, &error.message))
            .collect(),
    };
    let text = match &parsed.document {
        Ok(document) => converter.document(document),
        Err(error) => {
            converter.reject(error);
            String::new()
        }
    };
    if !converter.problems.is_empty() {
        return Err(NotConverted {
            problems: converter.problems,
        });
    }
    anyx::format(&text).map_err(|errors| NotConverted {
        problems: errors
            .into_iter()
            .map(|error| Problem {
                span: anyx::Span::new(0, source.len()),
                message: format!("converted to a file anyx can't read: {}", error.message),
            })
            .collect(),
    })
}

struct Converter<'s> {
    source: &'s str,
    comments: Comments<'s>,
    problems: Vec<Problem>,
}

/// A section, where it stands in the document, and how to write it.
enum Section<'d> {
    Metadata(&'d poentaro_grammar::DocumentMetadata),
    Parts(&'d poentaro_grammar::DocumentParts),
    Sequence(&'d poentaro_grammar::DocumentSequence),
    Preset(&'d poentaro_grammar::DocumentPreset),
    Score(&'d poentaro_grammar::DocumentScore),
    Unconverted(&'d poentaro_grammar::Unconverted),
}

impl Section<'_> {
    fn span(&self) -> grammar_anyx::Span {
        match self {
            Section::Metadata(section) => section.span,
            Section::Parts(section) => section.span,
            Section::Sequence(section) => section.span,
            Section::Preset(section) => section.span,
            Section::Score(section) => section.span,
            Section::Unconverted(section) => section.span,
        }
    }
}

impl Converter<'_> {
    fn document(&mut self, document: &Document) -> String {
        document.errors.iter().for_each(|error| self.reject(error));
        let sections = (document.metadata.iter().map(Section::Metadata))
            .chain(document.parts.iter().map(Section::Parts))
            .chain(document.sequence.iter().map(Section::Sequence))
            .chain(document.preset.iter().map(Section::Preset))
            .chain(document.score.iter().map(Section::Score))
            .chain(document.unconverted.iter().map(Section::Unconverted))
            .sorted_by_key(|section| section.span().start);
        // Presets, and what could not be converted, are one list each.
        let mut presets = String::new();
        let mut unconverted = String::new();
        let mut written = String::new();
        for section in sections {
            let comments = self.comments.about(section.span());
            let (place, text) = match section {
                Section::Metadata(section) => {
                    let metadata = self.metadata(&section.fields);
                    (&mut written, format!("metadata {metadata}"))
                }
                Section::Parts(section) => {
                    let parts = self.parts(&section.parts);
                    (&mut written, format!("parts {parts}"))
                }
                Section::Sequence(section) => {
                    let entries = self.sequence(&section.entries);
                    (&mut written, format!("sequence {entries}"))
                }
                Section::Preset(preset) => (&mut presets, self.preset(preset)),
                Section::Score(section) => {
                    let text = self.written(section.text.span);
                    (&mut written, format!("score {text}"))
                }
                Section::Unconverted(section) => {
                    (&mut unconverted, self.written(section.text.span).to_owned())
                }
            };
            place.push_str(&format!("{comments}{text},"));
        }
        for (name, items) in [("presets", presets), ("could not convert", unconverted)] {
            if !items.is_empty() {
                written.push_str(&format!("{name} [{items}],"));
            }
        }
        written + &self.comments.before(self.source.len() + 1)
    }

    /// `items` between `open` and `close`, with the comments left inside them.
    fn group(&mut self, open: char, items: &str, close: char, span: grammar_anyx::Span) -> String {
        let comments = self.comments.before(span.end);
        format!("{open}{items}{comments}{close}")
    }

    /// The source at `span`, as it is written.
    fn written(&self, span: grammar_anyx::Span) -> &str {
        &self.source[span.start..span.end]
    }

    fn reject(&mut self, error: &DecodeError) {
        self.problems.push(problem(error.span, &error.message()));
    }

    fn problem(&mut self, at: grammar_anyx::Span, message: &str) {
        self.problems.push(problem(at, message));
    }
}

fn problem(at: grammar_anyx::Span, message: &str) -> Problem {
    Problem {
        span: anyx::Span::new(at.start, at.end),
        message: message.to_owned(),
    }
}

/// A record's fields. A field set again replaces the earlier one, as the
/// document's reader does, since a config sets each once.
#[derive(Default)]
struct Fields {
    fields: Vec<Field>,
}

struct Field {
    key: String,
    text: String,
}

impl Fields {
    fn set(&mut self, key: impl Into<String>, comments: String, text: &str) {
        let key = key.into();
        self.fields.retain(|field| field.key != key);
        self.fields.push(Field {
            key,
            text: format!("{comments}{text},"),
        });
    }

    fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    fn text(&self) -> String {
        self.fields
            .iter()
            .map(|field| field.text.as_str())
            .collect()
    }
}
