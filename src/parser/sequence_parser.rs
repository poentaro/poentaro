use crate::ast::parsed::{BarLineKind, TempoChange};
use crate::error::{Span, Spanned};

/// Whether a `sequence` entry's `(...)` suffix names parts to omit or the
/// only parts to keep, for that one occurrence's playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartFilterKind {
    /// `(-abbrev -abbrev ...)` — omit these parts from this occurrence.
    Omit,
    /// `(abbrev abbrev ...)` — play only these parts on this occurrence.
    Only,
}

/// A `sequence` entry's optional `(...)` suffix: either a `(-abbrev ...)`
/// list of parts to omit, or an `(abbrev ...)` list of the only parts to
/// keep, for that one occurrence's playback (e.g. `Chorus(-S -A2)` or
/// `Chorus(S A2)`).
#[derive(Debug, Clone, PartialEq)]
pub struct PartFilter {
    pub kind: PartFilterKind,
    pub parts: Vec<String>,
    /// Byte span of each `parts` abbreviation (excluding any leading `-`),
    /// parallel to `parts`, used by rename-symbol to locate these references.
    pub part_spans: Vec<Span>,
}

/// A `sequence` entry's `WITH ([w] 2)` choice: the part plays its Nth line
/// (see `parser::alternative_lines`) in that one occurrence.
#[derive(Debug, Clone, PartialEq)]
pub struct LineChoice {
    pub part: String,
    /// Byte span of the part's abbreviation, for rename-symbol.
    pub part_span: Span,
    /// 1-based; 1 is the part's own line.
    pub line: u32,
    pub span: Span,
}

/// One label reference inside a `sequence` section.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceEntry {
    pub label: String,
    /// Byte span of just the label substring (not the `(...)` suffix), used
    /// by rename-symbol to locate this reference site.
    pub label_span: Span,
    /// Optional `(-abbrev ...)` / `(abbrev ...)` suffix naming part
    /// abbreviations to omit from, or restrict this occurrence's playback to.
    pub part_filter: Option<PartFilter>,
    /// The `WITH (...)` lines this occurrence plays.
    pub line_choices: Vec<LineChoice>,
    /// The `SET { ... }` section properties this occurrence changes.
    pub overrides: SectionOverrides,
    pub span: Span,
}

/// A `sequence` entry's `SET { ... }`: the directives that one occurrence of
/// the section changes, as if written on its first measure's directive line
/// (`bar_line` on its last measure's). Every field is `None` when not set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SectionOverrides {
    pub annotation: Option<Spanned<String>>,
    pub label: Option<Spanned<String>>,
    pub bpm: Option<Spanned<u32>>,
    pub tempo: Option<Spanned<TempoChange>>,
    /// As a score writes `key=`'s value (`Bb4`, `+2`); a shift resolves
    /// against the key in effect at the section.
    pub key: Option<Spanned<String>>,
    pub bar_line: Option<Spanned<BarLineKind>>,
    pub system_break: Option<Spanned<bool>>,
    pub merge_duplicate_measures_across_parts: Option<Spanned<bool>>,
    pub hide_resting_parts: Option<Spanned<bool>>,
}

impl SectionOverrides {
    /// Whether the entry has no `SET`, or an empty one.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The parsed `sequence` section: an ordered list of section-label
/// references defining playback order.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceSection {
    pub entries: Vec<SequenceEntry>,
}
