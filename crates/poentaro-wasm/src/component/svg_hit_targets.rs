//! Splits a page's invisible click/hover/playback rects out of its drawn
//! elements into `hit-target` data. Each such rect comes wrapped alone in a
//! tagged group (`wrap_click_target`, `render_lyric_playback_target`), and a
//! big score has thousands of them: as SVG elements they cost the browser
//! style, layout and hit-testing on every page while drawing nothing.
use super::*;
use crate::svg_types::{SvgElementOut, SvgKindOut, SvgVariantOut, TransparentRectRoleOut};

/// A page's elements with every hit-target group taken out, and those
/// targets in paint order.
pub(super) struct SplitPage<'a> {
    pub drawn: Vec<&'a SvgElementOut>,
    pub hit_targets: Vec<HitTarget>,
}

pub(super) fn split_hit_targets(elements: &[SvgElementOut]) -> SplitPage<'_> {
    let (hit_targets, drawn): (Vec<_>, Vec<_>) = elements
        .iter()
        .map(|element| hit_target_of(element).ok_or(element))
        .partition(Result::is_ok);
    SplitPage {
        drawn: drawn.into_iter().filter_map(Result::err).collect(),
        hit_targets: hit_targets.into_iter().filter_map(Result::ok).collect(),
    }
}

/// The hit target `element` stands for, if it is a tagged group holding
/// only an invisible playback or click-target rect.
fn hit_target_of(element: &SvgElementOut) -> Option<HitTarget> {
    let SvgKindOut::Group {
        children,
        tag: Some(tag),
    } = &element.kind
    else {
        return None;
    };
    let [rect] = children.as_slice() else {
        return None;
    };
    let (width, height, role) = match &rect.kind {
        SvgKindOut::PlaybackCursorRect { width, height } => (
            *width,
            *height,
            if matches!(rect.variant, Some(SvgVariantOut::Lyric)) {
                HitTargetRole::PlaybackLyricRect
            } else {
                HitTargetRole::PlaybackCursorRect
            },
        ),
        SvgKindOut::TransparentRect {
            width,
            height,
            role,
        } => (*width, *height, click_target_role(role)?),
        _ => return None,
    };
    Some(HitTarget {
        x: rect.x,
        y: rect.y,
        width,
        height,
        role,
        tag: tag_to_wit(tag),
    })
}

/// The section label's rects stay drawn: its background box is visible.
fn click_target_role(role: &TransparentRectRoleOut) -> Option<HitTargetRole> {
    match role {
        TransparentRectRoleOut::NoteClickTarget => Some(HitTargetRole::NoteClickTarget),
        TransparentRectRoleOut::LyricClickTarget => Some(HitTargetRole::LyricClickTarget),
        TransparentRectRoleOut::MeasureClickTarget => Some(HitTargetRole::MeasureClickTarget),
        TransparentRectRoleOut::BarNumberClickTarget => Some(HitTargetRole::BarNumberClickTarget),
        TransparentRectRoleOut::BarLineClickTarget => Some(HitTargetRole::BarLineClickTarget),
        TransparentRectRoleOut::PartLabelClickTarget => Some(HitTargetRole::PartLabelClickTarget),
        TransparentRectRoleOut::LyricLabelClickTarget => Some(HitTargetRole::LyricLabelClickTarget),
        TransparentRectRoleOut::SectionLabelBackground
        | TransparentRectRoleOut::SectionLabelClickTarget => None,
    }
}
