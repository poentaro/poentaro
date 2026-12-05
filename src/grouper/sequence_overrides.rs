//! A `sequence` entry's `SET { ... }`: the directives of that one occurrence
//! of a section, worked out as if the overrides were written on the section's
//! first directive line (`barline` on its last).

use super::directive_grouper::DirectiveGrouper;
use crate::ast::grouped::{MeasureDirectives, MultiPartMeasure};
use crate::ast::parsed::{KeyChange, ScoreEvent};
use crate::error::{Diagnostic, Span, Spanned};
use crate::parser::score::interleaved_parser::resolve_key_value;
use crate::parser::sequence_parser::SectionOverrides;

/// What the score's directive lines say, before any occurrence changes it.
pub(super) struct WrittenDirectives<'a> {
    pub events_per_measure: &'a [Vec<Spanned<ScoreEvent>>],
    pub merge_duplicate_measures_across_parts: bool,
    pub hide_resting_parts: bool,
}

/// The directives of one occurrence of a section, one per measure.
pub(super) struct OccurrenceDirectives {
    pub directives: Option<Vec<MeasureDirectives>>,
    pub diagnostics: Vec<Diagnostic>,
}

/// The directives of measures `start..=end` when `overrides` apply to them;
/// `None` when the entry sets nothing.
pub(super) fn occurrence_directives(
    written: &WrittenDirectives<'_>,
    measures: &[MultiPartMeasure],
    start: usize,
    end: usize,
    overrides: &SectionOverrides,
) -> OccurrenceDirectives {
    let none = || OccurrenceDirectives {
        directives: None,
        diagnostics: Vec::new(),
    };
    if overrides.is_empty() {
        return none();
    }
    let (Some(written_events), Some(up_to_start)) = (
        written.events_per_measure.get(..=end),
        measures.get(..=start),
    ) else {
        return none();
    };
    let mut diagnostics = Vec::new();
    let mut events = written_events.to_vec();
    let active_key = up_to_start
        .iter()
        .rev()
        .find_map(|measure| measure.key.clone())
        .unwrap_or_default();
    let first = first_measure_events(overrides, &active_key, &mut diagnostics);
    if let Some(start_events) = events.get_mut(start) {
        override_events(start_events, first);
        if overrides
            .system_break
            .as_ref()
            .is_some_and(|flag| !flag.value)
        {
            start_events.retain(|event| !matches!(event.value, ScoreEvent::SystemBreak));
        }
    }
    if let (Some(bar_line), Some(end_events)) = (&overrides.bar_line, events.get_mut(end)) {
        override_events(
            end_events,
            vec![Spanned::new(
                ScoreEvent::BarLine(bar_line.value),
                bar_line.span,
            )],
        );
    }
    let directives = DirectiveGrouper::new(
        written.merge_duplicate_measures_across_parts,
        written.hide_resting_parts,
    )
    .process_occurrence(&events, start);
    let set_spans = override_spans(overrides);
    diagnostics.extend(
        directives
            .iter()
            .flat_map(|measure| &measure.tempo_diagnostics)
            .filter(|diagnostic| set_spans.contains(&diagnostic.span()))
            .cloned(),
    );
    OccurrenceDirectives {
        directives: Some(directives),
        diagnostics,
    }
}

/// The events `SET` puts on the section's first measure. A `key` that
/// doesn't resolve is reported and left out.
fn first_measure_events(
    overrides: &SectionOverrides,
    active_key: &KeyChange,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Spanned<ScoreEvent>> {
    let key = overrides.key.as_ref().and_then(|key| {
        let (resolved, found) = resolve_key_value(&key.value, key.span, active_key);
        diagnostics.extend(found);
        resolved.map(|resolved| Spanned::new(ScoreEvent::KeyChange(resolved), key.span))
    });
    let event = |value: ScoreEvent, span: Span| Spanned::new(value, span);
    [
        overrides
            .bpm
            .as_ref()
            .map(|bpm| event(ScoreEvent::BpmChange(bpm.value), bpm.span)),
        overrides
            .tempo
            .as_ref()
            .map(|tempo| event(ScoreEvent::TempoChange(tempo.value.clone()), tempo.span)),
        key,
        overrides
            .annotation
            .as_ref()
            .map(|text| event(ScoreEvent::Annotation(text.value.clone()), text.span)),
        overrides
            .label
            .as_ref()
            .map(|text| event(ScoreEvent::LabelChange(text.value.clone()), text.span)),
        overrides
            .system_break
            .as_ref()
            .filter(|flag| flag.value)
            .map(|flag| event(ScoreEvent::SystemBreak, flag.span)),
        overrides
            .merge_duplicate_measures_across_parts
            .as_ref()
            .map(|flag| {
                event(
                    ScoreEvent::MergeDuplicateMeasuresAcrossPartsChange(flag.value),
                    flag.span,
                )
            }),
        overrides
            .hide_resting_parts
            .as_ref()
            .map(|flag| event(ScoreEvent::HideRestingPartsChange(flag.value), flag.span)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Puts `overrides` on a measure's directive events, dropping the written
/// events they replace.
fn override_events(written: &mut Vec<Spanned<ScoreEvent>>, overrides: Vec<Spanned<ScoreEvent>>) {
    written.retain(|event| {
        !overrides
            .iter()
            .any(|replacement| same_directive(&event.value, &replacement.value))
    });
    written.extend(overrides);
}

fn same_directive(written: &ScoreEvent, replacement: &ScoreEvent) -> bool {
    std::mem::discriminant(written) == std::mem::discriminant(replacement)
}

/// Where each `SET` field is written, to pick the tempo errors it caused.
fn override_spans(overrides: &SectionOverrides) -> Vec<Span> {
    [
        overrides.bpm.as_ref().map(|field| field.span),
        overrides.tempo.as_ref().map(|field| field.span),
    ]
    .into_iter()
    .flatten()
    .collect()
}
