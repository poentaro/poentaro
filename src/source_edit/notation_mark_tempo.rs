use super::{insert_at, remove_token, NotationMark};
use crate::ast::parsed::ParsedDocument;
use crate::error::Span;
use crate::parser::{
    self,
    score::{
        directive_keyword::{
            classify_directive_token, tokenize_directive_tokens, DirectiveKey, DirectiveToken,
        },
        measure_group,
    },
};
use crate::source_edit::range_edit::{overlaps_any, ByteRange, RangeEditResult, SourceEdit};

pub(super) fn tempo_edit(
    source: &str,
    ranges: &[ByteRange],
    parsed: ParsedDocument,
    mark: NotationMark,
) -> Option<RangeEditResult> {
    let score_text = parser::read_document(source, &[]).score;
    let groups = measure_group::collect_groups(&score_text.text);
    let score = crate::grouper::group(parsed).ok()?;
    let (index, measure) = score
        .measures
        .iter()
        .enumerate()
        .find(|(_, measure)| overlaps_any(ranges, measure.source_span))?;
    let group = groups.get(index)?;
    let (line, offset) = group.first()?;
    let has_directives = measure_group::directive_line_count(group) == 1;
    let (direction, ratio) = match mark {
        NotationMark::Ritardando => ("rit", 0.8),
        NotationMark::Accelerando => ("accel", 1.2),
        _ => return None,
    };
    let offset = score_text.offset + offset;
    if has_directives {
        let tokens = tokenize_directive_tokens(line).ok()?;
        for (token, relative) in &tokens {
            if let Some(DirectiveToken::Assignment {
                key: DirectiveKey::Tempo,
                value,
            }) = classify_directive_token(token)
            {
                if value.split_once(':').map(|(kind, _)| kind) != Some(direction) {
                    return None;
                }
                let start = offset + relative;
                let end = start + token.len();
                let edit = if tokens.len() == 1 {
                    let line_start = source.get(..start)?.rfind('\n').map_or(0, |pos| pos + 1);
                    let rest = source.get(end..)?;
                    let newline = rest.find('\n')?;
                    if rest.get(..newline)?.trim().is_empty() {
                        SourceEdit {
                            span: Span::new(line_start, end + newline + 1),
                            replacement: String::new(),
                        }
                    } else {
                        remove_token(source, Span::new(start, end))
                    }
                } else if *relative == 0 && source.get(end..)?.starts_with(' ') {
                    SourceEdit {
                        span: Span::new(start, end + 1),
                        replacement: String::new(),
                    }
                } else {
                    remove_token(source, Span::new(start, end))
                };
                return Some(RangeEditResult::from_edits(source, ranges, vec![edit]));
            }
        }
    }
    let fixed_bpm = score
        .measures
        .iter()
        .take(index + 1)
        .rev()
        .find_map(|measure| measure.bpm)?;
    let bpm = measure
        .playback_tempo
        .map_or(f64::from(fixed_bpm), |tempo| tempo.bpm_at(0.0));
    let target = (bpm * ratio).round().clamp(4.0, 60_000_000.0);
    if (direction == "rit" && target >= bpm) || (direction == "accel" && target <= bpm) {
        return None;
    }
    let directive = format!("tempo={direction}:{target}/4");
    let insertion = if has_directives {
        format!("{directive} ")
    } else {
        let indentation = source.get(..offset)?.rsplit('\n').next()?;
        format!("{directive}\n{indentation}")
    };
    Some(RangeEditResult::from_edits(
        source,
        ranges,
        vec![insert_at(offset, insertion)],
    ))
}
