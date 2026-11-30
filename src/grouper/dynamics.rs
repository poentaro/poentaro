use crate::ast::grouped::{GroupedMeasure, HairpinSegment, PositionedPartMark};
use crate::ast::parsed::PartMark;
use crate::error::{Span, Warning};

#[derive(Clone, Copy)]
pub(super) struct Position {
    pub(super) measure: usize,
    pub(super) column: u32,
}

pub(super) struct Hairpin {
    pub(super) from: Position,
    pub(super) to: Position,
    pub(super) crescendo: bool,
}

struct OpenHairpin {
    from: Position,
    crescendo: bool,
    span: Span,
}

pub(super) fn resolve(measures: &mut [GroupedMeasure]) {
    let mut open = None;
    let mut hairpins = Vec::new();
    for index in 0..measures.len() {
        let Some(measure) = measures.get_mut(index) else {
            continue;
        };
        let marks = std::mem::take(&mut measure.notes.part_marks);
        for PositionedPartMark { column, mark } in marks {
            let at = Position {
                measure: index,
                column,
            };
            match mark.value {
                PartMark::Level(_) | PartMark::Breath => {
                    if let Some(measure) = measures.get_mut(index) {
                        measure
                            .notes
                            .part_marks
                            .push(PositionedPartMark { column, mark });
                    }
                }
                PartMark::Start { crescendo } => {
                    if open.is_some() {
                        warn(
                            measures,
                            index,
                            mark.span,
                            "close the current hairpin with !end before starting another",
                        );
                    } else {
                        open = Some(OpenHairpin {
                            from: at,
                            crescendo,
                            span: mark.span,
                        });
                    }
                }
                PartMark::End => match open.take() {
                    Some(OpenHairpin {
                        from, crescendo, ..
                    }) if from.measure != at.measure || from.column < at.column => {
                        add_segments(measures, from, at, crescendo);
                        hairpins.push(Hairpin {
                            from,
                            to: at,
                            crescendo,
                        });
                    }
                    Some(_) => warn(
                        measures,
                        index,
                        mark.span,
                        "hairpin must span two different positions",
                    ),
                    None => warn(
                        measures,
                        index,
                        mark.span,
                        "!end has no matching hairpin start",
                    ),
                },
            }
        }
    }
    if let Some(OpenHairpin { from, span, .. }) = open {
        warn(measures, from.measure, span, "hairpin is missing !end");
    }
    super::dynamics_playback::resolve(measures, &hairpins);
}

fn warn(measures: &mut [GroupedMeasure], index: usize, span: Span, message: &str) {
    if let Some(measure) = measures.get_mut(index) {
        measure
            .notes
            .dynamics_warnings
            .push(Warning::new(span, message));
    }
}

fn add_segments(measures: &mut [GroupedMeasure], from: Position, to: Position, crescendo: bool) {
    let Some(span) = measures.get_mut(from.measure..=to.measure) else {
        return;
    };
    let lengths = span.iter().map(measure_length).collect::<Vec<_>>();
    let total = lengths
        .iter()
        .enumerate()
        .map(|(i, &length)| {
            let start = if i == 0 { from.column } else { 0 };
            let end = if from.measure + i == to.measure {
                to.column
            } else {
                length
            };
            end.saturating_sub(start)
        })
        .sum::<u32>();
    if total == 0 {
        return;
    }
    let mut offset = 0;
    let opening = |column| {
        let fraction = column as f32 / total as f32;
        if crescendo {
            fraction
        } else {
            1.0 - fraction
        }
    };
    for (i, (measure, length)) in span.iter_mut().zip(lengths).enumerate() {
        let first = i == 0;
        let last = from.measure + i == to.measure;
        let width = (if last { to.column } else { length }).saturating_sub(if first {
            from.column
        } else {
            0
        });
        if width > 0 {
            measure.notes.hairpins.push(HairpinSegment {
                from: first.then_some(from.column),
                to: last.then_some(to.column),
                start_opening: opening(offset),
                end_opening: opening(offset + width),
            });
        }
        offset += width;
    }
}

pub(super) fn measure_length(measure: &GroupedMeasure) -> u32 {
    let length = measure
        .notes
        .events
        .iter()
        .map(|event| event.duration())
        .sum::<u32>();
    if length == 0 {
        16 * measure.resolution_multiplier
    } else {
        length
    }
}
