#![allow(clippy::panic, clippy::disallowed_macros)]
//! Every fence tagged `poentaro` in `syntax.md` is a complete document that
//! must compile. Other fences (grammar fragments, placeholders) are ignored.

use itertools::Itertools;
use poentaro::error::Diagnostic;

struct Example<'a> {
    line_number: usize,
    source: &'a str,
}

const OPENING_FENCE: &str = "```poentaro\n";

fn find_examples(markdown: &str) -> Vec<Example<'_>> {
    markdown
        .match_indices(OPENING_FENCE)
        .map(|(start, fence)| {
            let line_number = markdown[..start].matches('\n').count() + 1;
            let body = &markdown[start + fence.len()..];
            let end = body
                .find("```")
                .unwrap_or_else(|| panic!("syntax.md:{line_number}: unclosed fence"));
            Example {
                line_number,
                source: &body[..end],
            }
        })
        .collect()
}

/// What stops the example from compiling, or `None` when it is valid.
fn failure(example: &Example) -> Option<String> {
    let anyx_errors = poentaro::document::anyx_errors(example.source, &[]);
    let problems = if anyx_errors.is_empty() {
        match poentaro::render_svgs_from_source(example.source, "syntax.md", &[]) {
            Ok(output) => output
                .diagnostics
                .iter()
                .filter(|diagnostic| matches!(diagnostic, Diagnostic::Error(_)))
                .map(|diagnostic| diagnostic.message())
                .collect_vec(),
            Err(error) => vec![error.to_string()],
        }
    } else {
        anyx_errors.iter().map(|error| error.message()).collect()
    };
    (!problems.is_empty())
        .then(|| format!("syntax.md:{}: {}", example.line_number, problems.join("; ")))
}

#[test]
fn syntax_md_examples_compile() {
    let examples = find_examples(include_str!("../../syntax.md"));
    assert!(!examples.is_empty(), "no ```poentaro examples in syntax.md");
    let failures = examples.iter().filter_map(failure).join("\n");
    assert!(failures.is_empty(), "{failures}");
}
