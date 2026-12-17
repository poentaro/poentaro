//! The comments of a `.poentaro` document, for the converter to keep.

use grammar_anyx::{Expression, Item, Sequence, Span, Token, TriviaKind};

/// The comments not yet written to the converted document.
pub(crate) struct Comments<'s> {
    source: &'s str,
    left: Vec<Comment>,
}

struct Comment {
    text: String,
    start: usize,
}

impl<'s> Comments<'s> {
    pub(crate) fn of(source: &'s str) -> Self {
        let tree = grammar_anyx::parse(source).syntax;
        let mut tokens = Vec::new();
        collect(&tree.sequence, &mut tokens);
        tokens.push(&tree.end);
        let left = tokens
            .into_iter()
            .flat_map(|token| token.leading.iter().chain(&token.trailing))
            .filter(|trivia| trivia.kind == TriviaKind::Comment)
            .map(|trivia| Comment {
                text: trivia.text.trim_end().to_owned(),
                start: trivia.span.start,
            })
            .collect();
        Comments { source, left }
    }

    /// The comments before `at`, each on its own line.
    pub(crate) fn before(&mut self, at: usize) -> String {
        self.take(|comment| comment.start < at)
    }

    /// The comments about what `span` writes: those before it, and the one
    /// after it on its last line. Those inside it are left, for its parts.
    pub(crate) fn about(&mut self, span: Span) -> String {
        let line_end = self.source[span.end..]
            .find('\n')
            .map_or(self.source.len(), |length| span.end + length);
        self.take(|comment| {
            comment.start < span.start || (span.end..line_end).contains(&comment.start)
        })
    }

    fn take(&mut self, wanted: impl Fn(&Comment) -> bool) -> String {
        let (taken, left) = std::mem::take(&mut self.left)
            .into_iter()
            .partition(|comment| wanted(comment));
        self.left = left;
        let taken: Vec<Comment> = taken;
        taken
            .iter()
            .map(|comment| format!("{}\n", comment.text))
            .fold(String::new(), |text, comment| match text.is_empty() {
                true => format!("\n{comment}"),
                false => text + &comment,
            })
    }
}

fn collect<'t>(sequence: &'t Sequence, tokens: &mut Vec<&'t Token>) {
    for element in &sequence.elements {
        collect_expression(&element.expression, tokens);
        tokens.extend(&element.comma);
    }
}

fn collect_expression<'t>(expression: &'t Expression, tokens: &mut Vec<&'t Token>) {
    match expression {
        Expression::Run(run) => {
            for piece in &run.items {
                match piece {
                    Item::Atom(token) | Item::Skipped(token) => tokens.push(token),
                    Item::Group(group) => {
                        tokens.push(&group.open);
                        collect(&group.sequence, tokens);
                        tokens.extend(&group.close);
                    }
                }
            }
        }
        Expression::Dot(binary) | Expression::Colon(binary) => {
            collect_expression(&binary.left, tokens);
            tokens.push(&binary.operator);
            collect_expression(&binary.right, tokens);
        }
    }
}
