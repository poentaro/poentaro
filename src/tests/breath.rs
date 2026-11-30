use super::*;
use crate::compiler::types::ElementContent;
use crate::renderer::new_types::SvgVariant;

const DEMO: &str = include_str!("../../demo/19-breath-marks.poentaro");
const FILENAME: &str = "breath.poentaro";

#[test]
fn a_breath_mark_before_the_last_beat_only_marks_its_own_part() {
    let score = compile(DEMO, FILENAME, &[]).unwrap();
    let baseline = compile(&DEMO.replace("!breath ", ""), FILENAME, &[]).unwrap();
    let compiled = compiler::compile(&score);
    let baseline = compiler::compile(&baseline);

    let rows = &compiled.blocks[0].rows;
    for (row, unmarked_row) in rows.iter().zip(&baseline.blocks[0].rows) {
        let notes: Vec<_> = row
            .elements
            .iter()
            .filter(|element| element.content != ElementContent::Breath)
            .collect();
        assert_eq!(notes, unmarked_row.elements.iter().collect::<Vec<_>>());
    }
    let marks: Vec<_> = rows
        .iter()
        .flat_map(|row| {
            row.elements.iter().filter_map(|element| {
                (element.content == ElementContent::Breath)
                    .then_some((row.source_part_index, element.column))
            })
        })
        .collect();
    assert_eq!(marks, [(0, 12)]);

    let output = render_documents_from_source_with_visibility(
        DEMO,
        FILENAME,
        &ResolvedPartVisibility::default(),
        &[],
        RenderView::default(),
    )
    .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let svg = serializer::serialize(&output.documents, None).concat();
    let variant = format!("data-variant=\"{}\"", SvgVariant::Breath.as_str());
    assert_eq!(svg.matches(&variant).count(), 1);
}
