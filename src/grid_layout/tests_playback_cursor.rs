use crate::ast::parsed::{Accidental, NumberedPitch, Offset};
use crate::compiler::types::{
    ColumnElement, CompileResult, ElementContent, MeasureBlock, MeasureRow, RowId,
};
use crate::grid_layout::types::Header;
use crate::render_config::RenderConfig;

fn no_header() -> Header {
    Header {
        title: None,
        subtitle: None,
        author: None,
        part_list: vec![],
        parts_list_columns: 3,
        sequence: None,
        title_font_size: 36.0,
        subtitle_font_size: 19.0,
        author_font_size: 14.0,
        sequence_font_size: 12.0,
        part_legend_font_size: 12.0,
        ..Default::default()
    }
}

/// A `notes+lyrics` part's notes row: two plain notes followed by a bar
/// line, sharing `source_part_index` with `lyric_verse_row`.
fn notes_row_with_two_notes() -> MeasureRow {
    MeasureRow {
        kind: crate::ast::parsed::PartKind::Notes,
        absorbed_rows: Vec::new(),
        id: RowId("V".to_string()),
        label: String::new(),
        elements: vec![
            ColumnElement {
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
            },
            ColumnElement {
                column: 1,
                content: ElementContent::NoteHead {
                    pitch: NumberedPitch::Two,
                    accidental: Accidental::Natural,
                    octave: 0,
                    dotted: false,
                    double_dotted: false,
                    fermata: false,
                    accent: false,
                    head_label: None,
                },
                note_id: Some(1),
            },
            ColumnElement {
                column: 2,
                content: ElementContent::BarLine,
                note_id: None,
            },
        ],
        source_part_index: 0,
    }
}

/// The sibling lyric-verse row that follows `notes_row_with_two_notes` —
/// see `ElementContent::Lyric`'s doc comment for why lyrics live in their
/// own row rather than the notes row's own elements.
fn lyric_verse_row() -> MeasureRow {
    MeasureRow {
        kind: crate::ast::parsed::PartKind::Lyrics {
            target_part_index: 0,
        },
        absorbed_rows: Vec::new(),
        id: RowId("V-lyrics-0".to_string()),
        label: String::new(),
        elements: vec![
            ColumnElement {
                column: 0,
                content: ElementContent::Lyric {
                    playback_notes: Vec::new(),
                    text: "Ho".to_string(),
                    ruby: None,
                    note_id: 0,
                },
                note_id: None,
            },
            ColumnElement {
                column: 1,
                content: ElementContent::Lyric {
                    playback_notes: Vec::new(),
                    text: "Ho".to_string(),
                    ruby: None,
                    note_id: 0,
                },
                note_id: None,
            },
            ColumnElement {
                column: 2,
                content: ElementContent::BarLine,
                note_id: None,
            },
        ],
        source_part_index: 1,
    }
}

fn test_render_config() -> RenderConfig {
    RenderConfig {
        row_height: 24,
        max_measures_per_system: Some(28),
        note_number_width: 8,
        part_label_width_pt: 40,
        lyrics_font_size: 14,
        notes_font_size: 14,
        note_dash_font_size: 14,
        chords_font_size: 14,
        hide_system_dividers: false,
        directive_row_offset: Offset::default(),
        measure_number_font_size: 10,
        section_label_font_size: 12,
        part_label_font_size: 12,
        page_number_font_size: 18,
        lyric_click_target_padding_pt: 12,
        notes_vertical_padding_pt: 0,
        section_label_vertical_padding_pt: 0,
        page_number_vertical_padding_pt: 0,
        notes_horizontal_padding_pt: 4,
        chords_horizontal_padding_pt: 4,
        lyrics_horizontal_padding_pt: 4,
        note_dash_horizontal_padding_pt: 4,
        ..Default::default()
    }
}

#[test]
fn note_playback_cursor_stops_above_the_independent_lyric_highlight() {
    let block = MeasureBlock {
        rows: vec![notes_row_with_two_notes(), lyric_verse_row()],
        decorations: vec![],
        diagnostics: vec![],
        represents_measures: 1,
        merge_duplicate_measures_across_parts: true,
        system_break: false,
        closing_bar_line: crate::compiler::types::BarLineKind::Single,
        source_span: crate::error::Span::new(0, 0),
    };

    let pages = crate::grid_layout::layout(
        &CompileResult {
            blocks: vec![block],
            slur_spans: vec![],
            tuplet_spans: vec![],
            lyric_links: vec![verse_link()],
        },
        &test_render_config(),
        &no_header(),
        crate::grid_layout::PageLayout::A4,
        None,
    )
    .pages;

    let targets = &pages[0].playback_cursor_targets;
    assert_eq!(
        targets.len(),
        2,
        "one highlight target per note, none for the lyric-only row itself"
    );
    for target in targets {
        assert_eq!(target.row_end - target.row_start, 5);
    }
}

#[cfg(test)]
#[path = "tests_playback_cursor_bar_line_snapping.rs"]
mod tests_bar_line_snapping;

/// The compile-time link from `lyric_verse_row` to its notes row.
fn verse_link() -> crate::compiler::types::LyricLink {
    crate::compiler::types::LyricLink {
        lyric_row_id: RowId("V-lyrics-0".to_string()),
        target_row_id: RowId("V".to_string()),
    }
}
