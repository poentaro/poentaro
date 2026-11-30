use crate::ast::grouped::Score;
use crate::ast::parsed::BarLineKind;

/// The `right` attribute of each `<measure>`, in order: the bar line its
/// `barline=` asks for, with the score's last measure ending in a final bar
/// unless it asks for another kind (as in the numbered view).
pub(super) fn right_bar_attributes(score: &Score) -> Vec<&'static str> {
    let last_index = score.measures.len().saturating_sub(1);
    score
        .measures
        .iter()
        .enumerate()
        .map(|(index, measure)| match measure.closing_bar_line {
            BarLineKind::Double => " right=\"dbl\"",
            BarLineKind::Final => " right=\"end\"",
            BarLineKind::Single if index == last_index => " right=\"end\"",
            BarLineKind::Single => "",
        })
        .collect()
}
