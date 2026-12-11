use crate::occurrence::number_repeats;

#[test]
fn only_repeated_labels_get_an_occurrence_number() {
    assert_eq!(
        number_repeats(["Verse", "Chorus", "Bridge", "Chorus"]),
        vec!["Verse", "Chorus\u{2060}₁", "Bridge", "Chorus\u{2060}₂"]
    );
}

#[test]
fn a_line_never_breaks_between_a_label_and_its_number() {
    assert_eq!(number_repeats(["副歌", "副歌"])[1], "副歌\u{2060}₂");
}

#[test]
fn occurrence_numbers_past_nine_use_every_digit() {
    let numbered = number_repeats(std::iter::repeat_n("A", 12));
    assert_eq!(numbered[11], "A\u{2060}₁₂");
}
