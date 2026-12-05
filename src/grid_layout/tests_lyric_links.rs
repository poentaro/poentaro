//! Grouping a note row with the lyric rows under it reads the score's
//! `lyric_links`, never anything stored on the rows themselves.

use crate::ast::parsed::{Accidental, NumberedPitch, PartKind};
use crate::compiler::types::{ColumnElement, ElementContent, LyricLink, MeasureRow, RowId};
use crate::grid_layout::layout::sings_along_to;
fn note_row(id: &str, source_part_index: usize) -> MeasureRow {
    MeasureRow {
        id: RowId(id.to_string()),
        label: id.to_string(),
        kind: PartKind::Notes,
        elements: vec![ColumnElement {
            column: 0,
            content: ElementContent::NoteHead {
                pitch: NumberedPitch::One,
                accidental: Accidental::Natural,
                octave: 0,
                dotted: false,
                double_dotted: false,
                fermata: false,
                accent: false,
                head_label: None,
            },
            note_id: Some(0),
        }],
        source_part_index,
        absorbed_rows: Vec::new(),
    }
}

fn lyric_row(id: &str, source_part_index: usize) -> MeasureRow {
    MeasureRow {
        kind: PartKind::Lyrics {
            target_part_index: 0,
        },
        elements: Vec::new(),
        ..note_row(id, source_part_index)
    }
}

fn link(lyric: &str, target: &str) -> LyricLink {
    LyricLink {
        lyric_row_id: RowId(lyric.to_string()),
        target_row_id: RowId(target.to_string()),
    }
}

#[test]
fn only_the_lyric_rows_linked_to_a_target_sing_along_to_it() {
    let melody = note_row("M", 0);
    let verse = lyric_row("V1", 1);
    let other_verse = lyric_row("W1", 2);
    let links = [link("V1", "M"), link("W1", "B")];

    assert!(sings_along_to(&links, &verse, &melody));
    assert!(!sings_along_to(&links, &other_verse, &melody));
    assert!(!sings_along_to(&links, &verse, &note_row("C", 0)));
}
