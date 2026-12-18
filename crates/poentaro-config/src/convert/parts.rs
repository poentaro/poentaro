//! `parts [ … ]`.

use itertools::Itertools;

use super::{Converter, Fields};
use crate::general_midi::{drum_name, program_name};
use grammar_anyx::{Node, Span};
use poentaro_grammar::{
    Abbreviation, DecodeError, Options, Part, PartKind, PartList, PartOption, Sound,
};

impl Converter<'_> {
    pub(super) fn parts(&mut self, parts: &PartList) -> String {
        let mut written = String::new();
        for part in &parts.part {
            match part {
                Err(error) => self.reject(error),
                Ok(part) => {
                    let comments = self.comments.about(part.span());
                    let part = self.part(part);
                    written.push_str(&format!("{comments}{part},"));
                }
            }
        }
        self.group('[', &written, ']', parts.span)
    }

    fn part(&mut self, part: &Part) -> String {
        match part {
            Part::Unconverted(unconverted) => {
                format!("could not convert {}", self.written(unconverted.text.span))
            }
            Part::Abbreviated {
                display,
                abbreviation,
                kind,
                ..
            } => {
                let display = self.written(display.span).to_owned();
                let abbreviation = self.abbreviation(&abbreviation.value);
                format!("{display} as {abbreviation} {}", self.part_kind(kind))
            }
            Part::Named { display, kind, .. } => {
                let display = self.written(display.span).to_owned();
                format!("{display} {}", self.part_kind(kind))
            }
        }
    }

    fn part_kind(&mut self, kind: &PartKind) -> String {
        let (text, options) = match kind {
            PartKind::Notes { options, .. } => ("notes".to_owned(), options),
            PartKind::Chords { options, .. } => ("chords".to_owned(), options),
            PartKind::Percussion { options, .. } => ("percussion".to_owned(), options),
            PartKind::Follow {
                target, options, ..
            } => (
                format!("follow {}", self.abbreviation(&target.value)),
                options,
            ),
            PartKind::Lyrics {
                targets, options, ..
            } => (
                format!("lyrics {}", self.abbreviations(&targets.value)),
                options,
            ),
        };
        let is_percussion = matches!(kind, PartKind::Percussion { .. });
        match options {
            Some(options) => {
                let options = self.part_options(options, is_percussion);
                format!("({text}) with {options}")
            }
            None => format!("({text})"),
        }
    }

    /// `[S, A1]` as `["S", "A1"]`.
    pub(super) fn abbreviations(
        &mut self,
        abbreviations: &[Result<Abbreviation, DecodeError>],
    ) -> String {
        let written = abbreviations
            .iter()
            .filter_map(|abbreviation| match abbreviation {
                Ok(abbreviation) => Some(self.abbreviation(abbreviation)),
                Err(error) => {
                    self.reject(error);
                    None
                }
            })
            .join(", ");
        format!("[{written}]")
    }

    fn part_options(&mut self, options: &Options, is_percussion: bool) -> String {
        let mut fields = Fields::default();
        for option in &options.part_option {
            let option = match option {
                Ok(option) => option,
                Err(error) => {
                    self.reject(error);
                    continue;
                }
            };
            let comments = self.comments.about(option.span());
            let (key, text) = match option {
                PartOption::Instrument { name, .. } => {
                    ("instrument", format!("instrument {}", self.words(name)))
                }
                PartOption::Range { value, .. } => ("range", self.range(value)),
                PartOption::Sound {
                    value: Sound::Voice(voice),
                    ..
                } => ("sound", self.voice(voice)),
                PartOption::Sound {
                    value: Sound::Program(number),
                    ..
                } => (
                    "sound",
                    self.sound(number.value, number.span, is_percussion),
                ),
                PartOption::Volume { percentage, .. } => (
                    "volume",
                    format!("volume ({} percent)", percentage.number.value),
                ),
                PartOption::Octave { signed_integer, .. } => {
                    ("octave", format!("octave {}", signed_integer.value))
                }
            };
            fields.set(key, comments, &text);
        }
        self.group('{', &fields.text(), '}', options.span)
    }

    /// A part's `chimera soprano`.
    fn voice(&mut self, voice: &poentaro_grammar::Words) -> String {
        let words = self.words(voice);
        let words = words.trim_matches('"');
        match words {
            "chimera soprano" | "chimera alto" | "chimera tenor" | "chimera bass" => {}
            _ => self.problem(voice.span, "no voice of this name"),
        }
        format!("sound ({words})")
    }

    fn sound(&mut self, number: i64, at: Span, is_percussion: bool) -> String {
        let (option, name) = match is_percussion {
            true => ("drum", drum_name(number)),
            false => ("sound", program_name(number)),
        };
        if name.is_none() {
            self.problem(at, "no General MIDI sound has this number");
        }
        format!("{option} ({})", name.unwrap_or("unset"))
    }

    /// `C3 to G4`, whose words are read flat, since `C3` splits a run.
    fn range(&mut self, value: &Node) -> String {
        let words = value.flat_words().unwrap_or_default();
        match words.as_slice() {
            [lowest, to, highest] if to.text == "to" => {
                format!("range from \"{}\" to \"{}\"", lowest.text, highest.text)
            }
            _ => {
                self.problem(value.span, "expected a range, like `C3 to G4`");
                String::new()
            }
        }
    }
}
