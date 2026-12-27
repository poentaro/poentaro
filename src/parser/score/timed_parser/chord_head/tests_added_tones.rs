use super::*;

fn added_tone(triad: TriadQuality, extension: Extension) -> ScoreEvent {
    chord(
        NumberedPitch::Four,
        Accidental::Natural,
        triad,
        Some(extension),
        None,
    )
}

#[test]
fn parses_every_added_tone_suffix() {
    [
        ("46", Extension::Sixth),
        ("469", Extension::SixthNinth),
        ("4add2", Extension::AddedSecond),
        ("4add4", Extension::AddedFourth),
        ("4add9", Extension::AddedNinth),
        ("4add11", Extension::AddedEleventh),
    ]
    .into_iter()
    .for_each(|(token, extension)| {
        assert_eq!(
            parse_symbol(token),
            added_tone(TriadQuality::Major, extension),
            "{token}"
        );
    });
}

#[test]
fn added_tones_follow_any_triad() {
    assert_eq!(
        parse_symbol("4madd9"),
        added_tone(TriadQuality::Minor, Extension::AddedNinth)
    );
    assert_eq!(
        parse_symbol("4m6"),
        added_tone(TriadQuality::Minor, Extension::Sixth)
    );
    assert_eq!(
        parse_symbol("4sus4add9"),
        added_tone(TriadQuality::Sus4, Extension::AddedNinth)
    );
}

#[test]
fn separate_chords_are_not_read_as_a_sixth() {
    ["1 6", "(1 6)", "1-6-"].into_iter().for_each(|line| {
        let (events, errors) = parse_line_with_errors(line);
        let chords = events
            .iter()
            .filter(|event| matches!(event, ScoreEvent::Chord(_)))
            .count();
        assert_eq!(chords, 2, "{line}");
        assert!(errors.is_empty(), "{line}");
    });
}

#[test]
fn unsupported_added_tone_warns() {
    let (_, errors) = parse_line_with_errors("1add5");
    assert!(matches!(
        errors.as_slice(),
        [Diagnostic::Warning(warning)] if warning.kind == WarningKind::ChordUnknownSuffix
    ));
}
