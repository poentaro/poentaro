//! Where a part's events fall in their measure, for elements placed by
//! `@tstamp`.

use crate::ast::grouped::{NoteEvent, PartSlice};

pub(super) struct TimedEvent<'a> {
    /// MEI `@tstamp`: beats of the time signature, counted from 1.
    pub(super) timestamp: f32,
    pub(super) event: &'a NoteEvent,
}

/// `slice`'s events, timed in a measure whose time signature has
/// `meter_unit` as its denominator.
pub(super) fn timed_events(
    slice: &PartSlice,
    meter_unit: u8,
) -> impl Iterator<Item = TimedEvent<'_>> {
    let multiplier = slice.resolution_multiplier.max(1);
    let sixteenths_per_unit = 16 / u32::from(meter_unit.max(1));
    slice.notes.events.iter().scan(0u32, move |column, event| {
        let start = *column;
        *column += event.duration() / multiplier;
        Some(TimedEvent {
            timestamp: 1.0 + start as f32 / sixteenths_per_unit as f32,
            event,
        })
    })
}
