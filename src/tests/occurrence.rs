use crate::occurrence::number_repeats;

#[test]
fn only_repeated_labels_get_an_occurrence_number() {
    assert_eq!(
        number_repeats(["Verse", "Chorus", "Bridge", "Chorus"]),
        vec!["Verse", "Chorus₁", "Bridge", "Chorus₂"]
    );
}

#[test]
fn occurrence_numbers_past_nine_use_every_digit() {
    let numbered = number_repeats(std::iter::repeat_n("A", 12));
    assert_eq!(numbered[11], "A₁₂");
}
