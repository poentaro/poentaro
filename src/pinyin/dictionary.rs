use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::sync::OnceLock;

use super::PinyinSyllable;

const LEXICON: &[u8] =
    include_bytes!("../../crates/poentaro-singer/src/render/data/mandarin.txt.gz");

pub(super) fn character_reading(character: char) -> Option<&'static str> {
    static READINGS: OnceLock<HashMap<char, String>> = OnceLock::new();
    READINGS
        .get_or_init(|| {
            BufReader::new(flate2::read::GzDecoder::new(LEXICON))
                .lines()
                .map_while(Result::ok)
                .filter_map(|line| {
                    let (text, reading) = line.split_once('\t')?;
                    let mut chars = text.chars();
                    let character = chars.next()?;
                    if chars.next().is_some() {
                        return None;
                    }
                    Some((character, PinyinSyllable::parse(reading)?.marked()))
                })
                .collect()
        })
        .get(&character)
        .map(String::as_str)
}
