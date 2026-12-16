use super::*;

#[test]
fn repairs_a_written_line_without_touching_other_parts_or_comments() {
    let source = r#"parts ["Lead" [L]: notes, "Other" [O]: notes],
score """
[O] 0 0 0 0
[L] broken // café

[O] 1 2 3 4

[L] 5 6 7 1
""",
"#;
    assert_eq!(
        extract_written_part_lines(source, "L").unwrap(),
        ["broken", "5 6 7 1"]
    );
    let result = apply_written_part_lines(source, "L", &["1 2\r\n3 4\n".into(), "5 6 7 1".into()]);
    assert_eq!(result.changed_measure_count, 1);
    assert_eq!(result.source.unwrap(), source.replace("broken", "1 2 3 4"));
    assert!(apply_written_part_lines(source, "L", &["1 2 3 4".into()])
        .source
        .is_none());
}
#[test]
fn edits_only_the_requested_alternative_in_a_crlf_score() {
    let source = concat!(
        "parts [\"Lead\" [L]: notes],\r\n",
        "score \"\"\"\r\n",
        "    [L] 1 2 3 4\r\n",
        "    [L] broken // café\r\n",
        "    \"\"\",\r\n",
    );
    assert_eq!(
        extract_written_part_lines(source, "L.2").unwrap(),
        ["broken"]
    );
    let result = apply_written_part_lines(source, "L.2", &["5 6 7 1".into()]);
    assert_eq!(result.source.unwrap(), source.replace("broken", "5 6 7 1"));
}
