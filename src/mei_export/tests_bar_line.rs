use super::mei_of;

#[test]
fn barlines_set_the_measure_right_attribute() {
    let mei = mei_of(
        r#"parts ["Melody" [m]: notes],

score """
    barline=double
    [m] 1 2 3 4

    barline=final
    [m] 1 2 3 4

    [m] 1 2 3 4

    [m] 1 2 3 4
    """,
"#,
    );
    let rights: Vec<&str> = mei
        .lines()
        .filter(|line| line.starts_with("<measure "))
        .map(|line| {
            line.split(" right=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or("")
        })
        .collect();
    assert_eq!(rights, vec!["dbl", "end", "", "end"]);
}
