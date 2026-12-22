//! The opening `<scoreDef>`: every staff's lines and clef, and the first key
//! and time signature.

use super::escape;
use super::pitch::key_signature;
use super::staves::StaffPart;
use crate::ast::grouped::TimeSignature;
use crate::ast::parsed::KeyChange;
use itertools::Itertools;

pub(super) fn score_def_xml(staves: &[StaffPart], key: &KeyChange, time: &TimeSignature) -> String {
    let staff_defs = staves
        .iter()
        .enumerate()
        .map(|(index, staff)| {
            if staff.lyrics_only {
                return lyrics_only_staff_def(index + 1, key, time);
            }
            format!(
                "<staffDef n=\"{}\" {}><label>{}</label><labelAbbr>{}</labelAbbr></staffDef>",
                index + 1,
                staff.clef.staff_attributes(),
                escape(&staff.label),
                escape(&staff.name)
            )
        })
        .join("\n");
    // `optimize` lets Verovio's `condense: "encoded"` hide empty staves per system.
    format!(
        "<scoreDef optimize=\"true\" key.sig=\"{}\" meter.count=\"{}\" meter.unit=\"{}\">\n<staffGrp symbol=\"bracket\" bar.thru=\"false\">\n{staff_defs}\n</staffGrp>\n</scoreDef>",
        key_signature(key),
        time.numerator,
        time.denominator
    )
}

/// A one-line staff with its line, clef, key and meter hidden, so only the
/// verses on its invisible notes show. Its own `takt` group shrinks its
/// barlines to a short tick, the least Verovio draws.
fn lyrics_only_staff_def(staff_number: usize, key: &KeyChange, time: &TimeSignature) -> String {
    format!(
        "<staffGrp bar.method=\"takt\"><staffDef n=\"{staff_number}\" lines=\"1\" lines.visible=\"false\"><clef shape=\"G\" line=\"1\" visible=\"false\"/><keySig sig=\"{}\" visible=\"false\"/><meterSig count=\"{}\" unit=\"{}\" visible=\"false\"/></staffDef></staffGrp>",
        key_signature(key),
        time.numerator,
        time.denominator
    )
}
