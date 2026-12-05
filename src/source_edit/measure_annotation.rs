use super::range_edit::{apply_edits, SourceEdit};
use crate::error::Span;
use crate::parser::score::{
    directive_keyword::{
        classify_directive_token, tokenize_directive_tokens, DirectiveKey, DirectiveToken,
    },
    measure_group,
};

struct AnnotationLocation {
    offset: usize,
    score_start: usize,
    has_directives: bool,
    annotation: Option<(Span, String)>,
}

fn locate(source: &str, measure: usize) -> Option<AnnotationLocation> {
    let score = crate::parser::read_document(source, &[]).score;
    let groups = measure_group::collect_groups(&score.text);
    let group = groups.get(measure)?;
    let (line, relative_offset) = group.first()?;
    let offset = score.offset + relative_offset;
    let has_directives = measure_group::directive_line_count(group) != 0;
    let mut annotation = None;
    if has_directives {
        for (token, relative) in tokenize_directive_tokens(line).ok()? {
            if let Some(DirectiveToken::Assignment {
                key: DirectiveKey::Annotation,
                value,
            }) = classify_directive_token(&token)
            {
                let text = value.strip_prefix('"')?.strip_suffix('"')?;
                let start = offset + relative;
                annotation = Some((Span::new(start, start + token.len()), text.to_owned()));
                break;
            }
        }
    }
    Some(AnnotationLocation {
        offset,
        score_start: score.offset,
        has_directives,
        annotation,
    })
}

/// Returns the annotation for a written measure, or empty text when it has none.
pub fn measure_annotation(source: &str, measure: usize) -> Option<String> {
    Some(
        locate(source, measure)?
            .annotation
            .map_or_else(String::new, |(_, text)| text),
    )
}

/// Updates the existing decorative annotation. Empty text removes it.
pub fn set_measure_annotation(source: &str, measure: usize, text: &str) -> Option<String> {
    let text = text.trim();
    if text.contains(['"', '\n', '\r']) {
        return None;
    }
    let location = locate(source, measure)?;
    let offset = location.offset;
    let prefix = source.get(..offset)?;
    let line_start = prefix.rfind('\n').map_or(0, |pos| pos + 1);
    let score_line_start = line_start.max(location.score_start);
    let directive = || format!("{}=\"{text}\"", DirectiveKey::Annotation.keyword());
    let (span, replacement) = match (location.annotation, text.is_empty()) {
        (Some((span, _)), false) => (span, directive()),
        (Some((span, _)), true) => {
            let tail = source.get(span.end..)?;
            if span.start == offset {
                if let Some(newline) = tail.find('\n').filter(|&end| tail[..end].trim().is_empty())
                {
                    (
                        Span::new(score_line_start, span.end + newline + 1),
                        String::new(),
                    )
                } else {
                    let whitespace = tail.len() - tail.trim_start_matches([' ', '\t']).len();
                    (Span::new(span.start, span.end + whitespace), String::new())
                }
            } else {
                let prefix = source.get(..span.start)?;
                (
                    Span::new(prefix.trim_end_matches([' ', '\t']).len(), span.end),
                    String::new(),
                )
            }
        }
        (None, true) => return Some(source.to_owned()),
        (None, false) => {
            let replacement = if location.has_directives {
                format!("{} ", directive())
            } else {
                let indentation = source.get(score_line_start..offset)?;
                let newline = if source
                    .get(..offset)?
                    .ends_with(&format!("\r\n{indentation}"))
                {
                    "\r\n"
                } else {
                    "\n"
                };
                format!("{}{newline}{indentation}", directive())
            };
            (Span::new(offset, offset), replacement)
        }
    };
    Some(apply_edits(source, vec![SourceEdit { span, replacement }]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"parts ["Melody" [M]: notes],
score """
    label="Verse" bpm=96
    [M] 1 2 3 4

    [M] 4 3 2 1
    """,
"#;

    #[test]
    fn adds_edits_and_clears_an_annotation_alongside_other_directives() {
        let added = set_measure_annotation(SOURCE, 0, "等一下 // cue").unwrap();
        assert!(added.contains(r#"annotation="等一下 // cue" label="Verse" bpm=96"#));
        assert_eq!(
            measure_annotation(&added, 0).as_deref(),
            Some("等一下 // cue")
        );
        let edited = set_measure_annotation(&added, 0, "Watch the conductor").unwrap();
        assert_eq!(
            measure_annotation(&edited, 0).as_deref(),
            Some("Watch the conductor")
        );
        assert_eq!(
            set_measure_annotation(&edited, 0, "").as_deref(),
            Some(SOURCE)
        );
    }

    #[test]
    fn adds_and_removes_a_standalone_annotation_without_leaving_an_empty_line() {
        let added = set_measure_annotation(SOURCE, 1, "Quietly").unwrap();
        assert!(added.contains("    annotation=\"Quietly\"\n    [M] 4 3 2 1"));
        assert_eq!(measure_annotation(&added, 1).as_deref(), Some("Quietly"));
        assert_eq!(
            set_measure_annotation(&added, 1, " ").as_deref(),
            Some(SOURCE)
        );
        assert!(set_measure_annotation(SOURCE, 1, "\"invalid\"").is_none());
    }
}
