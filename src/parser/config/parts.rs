//! Reads `parts [ … ]`.

use std::collections::HashSet;

use super::{content, fitting, set_text, whole};
use crate::ast::parsed::{
    parse_midi_note_name, PartDecl, PartKind, PitchRange, RangeInstrument, SingingVoice, Soundfont,
};
use crate::error::{RecoverableError, Span, Spanned};
use crate::parser::parts_parser::{
    checked_octave_offset, checked_range_instrument, checked_volume, checked_written_range,
    resolve_declarations, LyricTarget, RawDecl, RawKind,
};
use poentaro_config::{self as config, drum_number, program_number, Percentage, Sound, Written};

pub(super) fn read_parts(
    parts: &Written<Vec<Written<config::Part>>>,
    document: Span,
) -> (Vec<PartDecl>, Vec<RecoverableError>) {
    let mut errors = Vec::new();
    let mut seen = HashSet::new();
    let mut raw = Vec::new();
    for element in &parts.value {
        match part(element, &mut errors) {
            Some(part) if seen.insert(part.abbreviation.clone()) => raw.push(part),
            Some(part) => errors.push(RecoverableError::parts_duplicate_abbreviation(
                part.span,
                &part.abbreviation,
            )),
            None => {}
        }
    }
    let declarations = resolve_declarations(raw, &mut errors);
    if declarations.is_empty() && errors.is_empty() {
        let section = parts.place.map_or(document, |_| whole(parts));
        errors.push(RecoverableError::parts_empty_section(section));
    }
    (declarations, errors)
}

fn part(part: &Written<config::Part>, errors: &mut Vec<RecoverableError>) -> Option<RawDecl> {
    let (display, abbreviation, kind, options) = match &part.value {
        config::Part::DisplayKind { display, kind } => (display, display, kind, None),
        config::Part::With {
            display,
            kind,
            options,
        } => (display, display, kind, Some(options)),
        config::Part::As {
            display,
            abbreviation,
            kind,
        } => (display, abbreviation, kind, None),
        config::Part::AsWith {
            display,
            abbreviation,
            kind,
            options,
        } => (display, abbreviation, kind, Some(options)),
        config::Part::CouldNotConvert { text } => {
            errors.push(RecoverableError::anyx_invalid(
                whole(part),
                format!(
                    "this could not be converted to the new syntax: {}",
                    text.value
                ),
            ));
            return None;
        }
    };
    let kind = raw_kind(kind);
    let options = options
        .map(|options| part_options(options, &kind, errors))
        .unwrap_or_default();
    Some(RawDecl {
        display_name: display.value.clone(),
        abbreviation: abbreviation.value.clone(),
        abbreviation_span: content(abbreviation),
        span: whole(part),
        kind,
        range_instrument: options.range_instrument,
        written_range: options.written_range,
        soundfont: options.soundfont,
        volume: options.volume,
        octave_offset: options.octave_offset,
        singing_voice: options.singing_voice,
    })
}

fn raw_kind(kind: &config::PartKind) -> RawKind {
    match kind {
        config::PartKind::Notes => RawKind::Concrete(PartKind::Notes),
        config::PartKind::Chords => RawKind::Concrete(PartKind::Chords),
        config::PartKind::Percussion => RawKind::Concrete(PartKind::Percussion),
        config::PartKind::Follow { target } => RawKind::Follow {
            target: target.value.clone(),
            target_span: content(target),
        },
        config::PartKind::Lyrics { targets } => RawKind::Lyrics {
            targets: targets
                .iter()
                .map(|target| LyricTarget {
                    abbreviation: target.value.clone(),
                    span: content(target),
                })
                .collect(),
        },
    }
}

#[derive(Default)]
struct PartOptions {
    range_instrument: Option<RangeInstrument>,
    written_range: Option<PitchRange>,
    soundfont: Option<Soundfont>,
    volume: Option<u8>,
    octave_offset: Option<i8>,
    singing_voice: Option<Spanned<SingingVoice>>,
}

fn part_options(
    options: &config::PartOptions,
    kind: &RawKind,
    errors: &mut Vec<RecoverableError>,
) -> PartOptions {
    let range_instrument = set_text(&options.instrument).and_then(|name| {
        let at = content(&options.instrument);
        let instrument = RangeInstrument::from_keyword(&name.replace(' ', "_"));
        if instrument.is_none() {
            errors.push(RecoverableError::parts_unknown_instrument(at, &name));
        }
        instrument.map(|instrument| Spanned::new(instrument, at))
    });
    let written_range = written_range(options, errors);
    PartOptions {
        range_instrument: checked_range_instrument(range_instrument, kind, errors),
        written_range: checked_written_range(written_range, kind, errors),
        soundfont: program_number(&options.sound)
            .or(drum_number(&options.drum))
            .map(Soundfont),
        volume: match &*options.volume {
            Percentage::Unset => None,
            Percentage::Percent { level } => {
                fitting(level, errors).map(|number| checked_volume(number, whole(level), errors))
            }
        },
        // A `follow` part that leaves the octave out takes its target's.
        octave_offset: options
            .octave
            .place
            .and_then(|_| fitting(&options.octave, errors))
            .map(|number| checked_octave_offset(number, whole(&options.octave), errors)),
        singing_voice: singing_voice(&options.sound)
            .map(|voice| Spanned::new(voice, whole(&options.sound))),
    }
}

fn singing_voice(sound: &Sound) -> Option<SingingVoice> {
    match sound {
        Sound::ChimeraSoprano => Some(SingingVoice::Soprano),
        Sound::ChimeraAlto => Some(SingingVoice::Alto),
        Sound::ChimeraTenor => Some(SingingVoice::Tenor),
        Sound::ChimeraBass => Some(SingingVoice::Bass),
        _ => None,
    }
}

fn written_range(
    options: &config::PartOptions,
    errors: &mut Vec<RecoverableError>,
) -> Option<Spanned<PitchRange>> {
    let mut pitch = |name: &Written<String>| {
        let text = set_text(name)?;
        let midi = parse_midi_note_name(&text);
        if midi.is_none() {
            errors.push(RecoverableError::parts_malformed_range_pitch(
                content(name),
                &text,
            ));
        }
        midi
    };
    let (lowest, highest) = (pitch(&options.lowest), pitch(&options.highest));
    let at = Span::new(whole(&options.lowest).start, whole(&options.highest).end);
    Some(Spanned::new(
        PitchRange {
            lowest: lowest?,
            highest: highest?,
        },
        at,
    ))
}
