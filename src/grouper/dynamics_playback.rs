use crate::ast::grouped::GroupedMeasure;
use crate::ast::parsed::PartMark;

use super::dynamics::{measure_length, Hairpin, Position};

pub(crate) const DEFAULT_VELOCITY: u8 = 80;
const HAIRPIN_STEP: u8 = 24;
const MIN_VELOCITY: u8 = 1;
const MAX_VELOCITY: u8 = 127;

struct MarkedVelocity {
    position: Position,
    velocity: u8,
}

#[derive(Clone, Copy)]
struct Level {
    time: f64,
    velocity: u8,
    ramps_from_previous: bool,
}

pub(super) fn resolve(measures: &mut [GroupedMeasure], hairpins: &[Hairpin]) {
    let mut marks = marked_velocities(measures).peekable();
    if hairpins.is_empty() && marks.peek().is_none() {
        return;
    }
    let offsets: Vec<_> = measures
        .iter()
        .scan(0.0, |offset, measure| {
            let start = *offset;
            *offset += units(measure, measure_length(measure));
            Some(start)
        })
        .collect();
    let time_at = |position: Position| {
        offsets.get(position.measure).copied().unwrap_or_default()
            + measures
                .get(position.measure)
                .map_or(0.0, |measure| units(measure, position.column))
    };
    let marks = marks.map(|mark| Level {
        time: time_at(mark.position),
        velocity: mark.velocity,
        ramps_from_previous: false,
    });
    let levels = playback_levels(marks, hairpins, time_at);
    assign_attacks(measures, offsets, levels);
}

fn marked_velocities(measures: &[GroupedMeasure]) -> impl Iterator<Item = MarkedVelocity> + '_ {
    measures.iter().enumerate().flat_map(|(measure, grouped)| {
        grouped.notes.part_marks.iter().filter_map(move |mark| {
            let PartMark::Level(level) = mark.mark.value else {
                return None;
            };
            Some(MarkedVelocity {
                position: Position {
                    measure,
                    column: mark.column,
                },
                velocity: velocity(level)?,
            })
        })
    })
}

fn assign_attacks(measures: &mut [GroupedMeasure], offsets: Vec<f64>, levels: Vec<Level>) {
    let mut levels = levels.into_iter().peekable();
    let mut current = Level {
        time: 0.0,
        velocity: DEFAULT_VELOCITY,
        ramps_from_previous: false,
    };
    for (measure, offset) in measures.iter_mut().zip(offsets) {
        let mut column = 0;
        let multiplier = measure.resolution_multiplier.max(1);
        measure.notes.attack_velocities = measure
            .notes
            .events
            .iter()
            .map(|event| {
                let time = offset + f64::from(column) / f64::from(multiplier);
                column += event.duration();
                while let Some(next) = levels.next_if(|next| next.time <= time) {
                    current = next;
                }
                match levels.peek().filter(|next| next.ramps_from_previous) {
                    Some(next) => {
                        let progress = (time - current.time) / (next.time - current.time);
                        let start = f64::from(current.velocity);
                        (start + progress * (f64::from(next.velocity) - start)).round() as u8
                    }
                    None => current.velocity,
                }
            })
            .collect();
    }
}

fn units(measure: &GroupedMeasure, column: u32) -> f64 {
    f64::from(column) / f64::from(measure.resolution_multiplier.max(1))
}

fn playback_levels(
    marks: impl Iterator<Item = Level>,
    hairpins: &[Hairpin],
    time_at: impl Fn(Position) -> f64,
) -> Vec<Level> {
    let mut marks = marks.peekable();
    let mut levels: Vec<Level> = Vec::new();
    for hairpin in hairpins {
        let start = time_at(hairpin.from);
        let end = time_at(hairpin.to);
        if start >= end {
            continue;
        }
        while let Some(mark) = marks.next_if(|mark| mark.time <= start) {
            levels.push(mark);
        }
        let start_velocity = levels
            .last()
            .map_or(DEFAULT_VELOCITY, |level| level.velocity);
        levels.push(Level {
            time: start,
            velocity: start_velocity,
            ramps_from_previous: false,
        });
        while let Some(mark) = marks.next_if(|mark| mark.time <= end) {
            levels.push(Level {
                ramps_from_previous: true,
                ..mark
            });
        }
        if let Some(last) = levels.last().filter(|last| last.time < end) {
            let end_velocity = if hairpin.crescendo {
                last.velocity.saturating_add(HAIRPIN_STEP).min(MAX_VELOCITY)
            } else {
                last.velocity.saturating_sub(HAIRPIN_STEP).max(MIN_VELOCITY)
            };
            levels.push(Level {
                time: end,
                velocity: end_velocity,
                ramps_from_previous: true,
            });
        }
    }
    levels.extend(marks);
    levels
}

fn velocity(level: &str) -> Option<u8> {
    match level {
        "pp" => Some(36),
        "p" => Some(48),
        "mp" => Some(64),
        "mf" => Some(DEFAULT_VELOCITY),
        "f" => Some(96),
        "ff" => Some(112),
        _ => None,
    }
}
