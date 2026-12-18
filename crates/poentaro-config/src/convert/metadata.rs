//! `metadata { … }`, and the metadata a preset changes.

use itertools::Itertools;

use super::{Converter, Fields};
use poentaro_grammar::{
    DecodeError, Flag, FlagField, FontFamily, Keyed, MetadataField, MetadataRecord, NumberField,
    StyleField, TextStyle,
};

/// Metadata's fields. Each kind of text's style is gathered in one record.
#[derive(Default)]
pub(super) struct Metadata {
    fields: Fields,
    styles: Vec<Style>,
    unconverted: Vec<String>,
}

struct Style {
    kind: String,
    comments: String,
    fields: Fields,
}

impl Metadata {
    pub(super) fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.styles.is_empty() && self.unconverted.is_empty()
    }

    pub(super) fn fields(&self) -> String {
        let styles = self
            .styles
            .iter()
            .map(|style| {
                format!(
                    "{}{} {{{}}},",
                    style.comments,
                    style.kind,
                    style.fields.text()
                )
            })
            .join("");
        let styles = match styles.is_empty() {
            true => String::new(),
            false => format!("styles {{{styles}}},"),
        };
        let unconverted = match self.unconverted.is_empty() {
            true => String::new(),
            false => format!("could not convert [{}],", self.unconverted.join(", ")),
        };
        format!("{}{styles}{unconverted}", self.fields.text())
    }

    fn style(&mut self, kind: &str, comments: String) -> &mut Fields {
        let index = match self.styles.iter().position(|style| style.kind == kind) {
            Some(index) => index,
            None => {
                self.styles.push(Style {
                    kind: kind.to_owned(),
                    comments: String::new(),
                    fields: Fields::default(),
                });
                self.styles.len() - 1
            }
        };
        let style = &mut self.styles[index];
        style.comments.push_str(&comments);
        &mut style.fields
    }
}

impl Converter<'_> {
    pub(super) fn metadata(&mut self, record: &MetadataRecord) -> String {
        let mut metadata = Metadata::default();
        for field in &record.metadata_field {
            self.metadata_field(&mut metadata, field.as_ref());
        }
        self.group('{', &metadata.fields(), '}', record.span)
    }

    pub(super) fn metadata_field(
        &mut self,
        metadata: &mut Metadata,
        field: Result<&MetadataField, &DecodeError>,
    ) {
        let field = match field {
            Ok(field) => field,
            Err(error) => return self.reject(error),
        };
        let comments = self.comments.about(Keyed::span(field));
        let key = field.key_words();
        let text = match field {
            MetadataField::Text(text) => {
                format!("{key} {}", self.written(text.text().span))
            }
            MetadataField::Style(style) => return self.style(metadata, style, comments),
            MetadataField::Number(number) => number_text(number),
            MetadataField::Flag(flag) => flag_text(flag),
            MetadataField::DirectiveRowOffset { offset, .. } => {
                format!("{key} ({} by {})", offset.x.value, offset.y.value)
            }
            MetadataField::CouldNotConvert { text, .. } => {
                let text = self.written(text.span).to_owned();
                return metadata.unconverted.push(format!("{comments}{text}"));
            }
        };
        metadata.fields.set(key, comments, &text);
    }

    fn style(&mut self, metadata: &mut Metadata, style: &TextStyle, comments: String) {
        let key = style.key_words();
        let kind = key.strip_suffix(" style").unwrap_or(&key);
        let fields = metadata.style(kind, comments);
        for field in &style.style().style_field {
            match field {
                Err(error) => self.reject(error),
                Ok(field) => {
                    let comments = self.comments.about(Keyed::span(field));
                    fields.set(field.key_words(), comments, &style_text(field));
                }
            }
        }
    }
}

fn number_text(field: &NumberField) -> String {
    let number = field.number().value;
    match field {
        NumberField::RowHeight { .. } => format!("row height ({number} points)"),
        NumberField::MaxMeasuresPerSystem { .. } => {
            format!("at most ({number} measures) per system")
        }
        NumberField::NoteNumberWidth { .. } => format!("note number width ({number} points)"),
        NumberField::PartsListColumns { .. } => format!("parts list in ({number} columns)"),
        NumberField::PartLabelWidthPt { .. } => format!("part label width ({number} points)"),
        NumberField::PageMarginPt { .. } => format!("page margin ({number} points)"),
        NumberField::DynamicsFontSize { .. } => format!("dynamics font size ({number} points)"),
    }
}

fn flag_text(field: &FlagField) -> String {
    let flag = field.flag();
    match field {
        FlagField::MergeDuplicateMeasuresAcrossParts { .. } => merging(flag),
        FlagField::HideRestingParts { .. } => resting_parts(flag),
        FlagField::HideSystemDividers { .. } => {
            format!("({}) system dividers", hidden(flag))
        }
        FlagField::ShowPinyin { .. } => format!("({}) pinyin", shown(flag)),
    }
}

/// `merge duplicate measures across parts : yes`.
pub(super) fn merging(flag: &Flag) -> String {
    let merging = if flag.is_yes() { "merge" } else { "separate" };
    format!("({merging}) duplicate measures across parts")
}

/// `hide resting parts : yes`.
pub(super) fn resting_parts(flag: &Flag) -> String {
    format!("({}) resting parts", hidden(flag))
}

fn hidden(flag: &Flag) -> &'static str {
    if flag.is_yes() {
        "hide"
    } else {
        "show"
    }
}

fn shown(flag: &Flag) -> &'static str {
    if flag.is_yes() {
        "show"
    } else {
        "hide"
    }
}

fn style_text(field: &StyleField) -> String {
    match field {
        StyleField::FontSize { size, .. } => format!("font size ({} points)", size.value),
        StyleField::HorizontalPaddingPt { points, .. } => {
            format!("horizontal padding ({} points)", points.value)
        }
        StyleField::VerticalPaddingPt { points, .. } => {
            format!("vertical padding ({} points)", points.value)
        }
        StyleField::Bold { flag, .. } => either(flag, "(bold)", "(regular)"),
        StyleField::Italic { flag, .. } => either(flag, "(italic)", "(upright)"),
        StyleField::Underline { flag, .. } => format!("({}) underline", shown(flag)),
        StyleField::FontFamily { family, .. } => match family {
            FontFamily::Serif(_) => "(serif)",
            FontFamily::SansSerif { .. } => "(sans serif)",
            FontFamily::Monospace(_) => "(monospace)",
        }
        .to_owned(),
    }
}

fn either(flag: &Flag, yes: &str, no: &str) -> String {
    if flag.is_yes() { yes } else { no }.to_owned()
}
