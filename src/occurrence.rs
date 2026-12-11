//! Telling apart the occurrences of a label that appears more than once.

use itertools::Itertools;
use std::collections::HashMap;

/// `labels` with a subscript occurrence number on every one that appears
/// more than once: `[Verse, Chorus, Chorus]` gives
/// `[Verse, Chorus₁, Chorus₂]`.
pub fn number_repeats<'a>(labels: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let labels = labels.into_iter().collect_vec();
    let counts = labels.iter().copied().counts();
    let mut seen = HashMap::<&str, usize>::new();
    labels
        .into_iter()
        .map(|label| {
            if counts.get(&label).copied().unwrap_or(0) < 2 {
                return label.to_owned();
            }
            let occurrence = seen.entry(label).or_insert(0);
            *occurrence += 1;
            format!("{label}{}", subscript(*occurrence))
        })
        .collect()
}

/// Each sequence entry as its picker row reads, numbered like the page
/// turns' sections: `Chorus₂ (-A)`.
pub fn numbered_sequence_labels(entries: &[crate::ast::grouped::SequenceSpan]) -> Vec<String> {
    let labels = number_repeats(entries.iter().map(|entry| entry.label.as_str()));
    entries
        .iter()
        .zip(labels)
        .map(|(entry, label)| format!("{label}{}", entry.display_suffix()))
        .collect()
}

/// `n` in Unicode subscript digits: 12 is `₁₂`.
fn subscript(n: usize) -> String {
    n.to_string()
        .chars()
        .filter_map(|digit| digit.to_digit(10))
        .filter_map(|digit| char::from_u32('₀' as u32 + digit))
        .collect()
}
