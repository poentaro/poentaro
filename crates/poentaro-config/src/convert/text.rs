//! The text a document's bare words stand for, which a config quotes.

use grammar_anyx::Node;
use itertools::Itertools;
use poentaro_grammar::{Abbreviation, CallName, Label, Words};

use super::Converter;

impl Converter<'_> {
    pub(super) fn abbreviation(&mut self, abbreviation: &Abbreviation) -> String {
        match abbreviation {
            Abbreviation::Text(text) => self.written(text.span).to_owned(),
            Abbreviation::Number(number) => quoted(&number.value.to_string()),
            Abbreviation::Written {
                name, arguments, ..
            } => self.flat(name, arguments),
        }
    }

    pub(super) fn words(&mut self, words: &Words) -> String {
        self.flat(&words.name, &words.arguments)
    }

    pub(super) fn label(&mut self, label: &Label) -> String {
        match label {
            Label::Text(text) => self.written(text.span).to_owned(),
            Label::Words(words) => self.words(words),
        }
    }

    /// A call's words in quotes, with a space between two names and nothing
    /// between anything else: `A1 & T` is `"A1&T"`.
    fn flat(&mut self, name: &CallName, arguments: &[Node]) -> String {
        let words = match name.flat_words(arguments) {
            Ok(words) => words,
            Err(node) => {
                self.problem(node.span, "expected a word, number or string here");
                return String::new();
            }
        };
        let gaps =
            std::iter::once("").chain(words.iter().tuple_windows().map(|(before, after)| {
                match before.is_name_or_keyword() && after.is_name_or_keyword() {
                    true => " ",
                    false => "",
                }
            }));
        let text: String = gaps
            .zip(&words)
            .map(|(gap, word)| format!("{gap}{}", word.text))
            .collect();
        quoted(&text)
    }
}

pub(super) fn quoted(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}
