use super::make_header_rows;
use crate::grid_layout::expand::make_footer_row;
use crate::grid_layout::page_layout::PageLayout;
use crate::grid_layout::part_label_width::part_label_width_pt;
use crate::grid_layout::types::GridRow;
use crate::grid_layout::types::Header;
use crate::render_config::RenderConfig;

/// Height (points) available to systems on the first page versus every later
/// page, which differ because later pages carry only the small running title.
/// A continuous page has no height limit, so every system lands on it. A
/// screen page is as tall as the preview, minus its thin margins.
#[derive(Clone, Copy)]
pub(super) struct PageUsableHeights {
    first_page: f32,
    later_pages: f32,
}

impl PageUsableHeights {
    pub(super) fn new(header: &Header, config: &RenderConfig, page_layout: PageLayout) -> Self {
        let page_height_pt = match page_layout {
            PageLayout::Paged(size) => size.height_pt,
            PageLayout::Continuous(_) => f32::INFINITY,
            PageLayout::Screen(page) => page.page_height_pt(),
        };
        let base = config.row_height as f32;
        // Only a fixed-size page has a footer, the page number.
        let footer_h = match page_layout {
            PageLayout::Paged(_) => base * 0.40,
            PageLayout::Continuous(_) | PageLayout::Screen(_) => 0.0,
        };
        let below_header = |is_first_page: bool| {
            let header_h: f32 = make_header_rows(header, base, is_first_page)
                .iter()
                .map(|r| r.height_pt)
                .sum();
            config.page_frame().usable_height_pt(page_height_pt) - header_h - footer_h
        };
        Self {
            first_page: below_header(true),
            later_pages: below_header(false),
        }
    }

    pub(super) fn for_page(self, page_index: usize) -> f32 {
        if page_index == 0 {
            self.first_page
        } else {
            self.later_pages
        }
    }
}

/// Adds a fixed-size page's footer, the page number, to `rows`, and
/// returns the page's height: the page size's, a continuous page's content
/// plus its margins, or a screen page's own height, unless one system is
/// taller.
pub(super) fn finish_page(
    rows: &mut Vec<GridRow>,
    page_layout: PageLayout,
    config: &RenderConfig,
    page_num: u32,
    total_pages: u32,
) -> f32 {
    let frame = config.page_frame();
    let body_height: f32 = rows.iter().map(|r| r.height_pt).sum();
    match page_layout {
        PageLayout::Paged(size) => {
            let remaining_height = frame.usable_height_pt(size.height_pt) - body_height;
            rows.push(make_footer_row(
                config,
                page_num,
                total_pages,
                remaining_height,
            ));
            size.height_pt
        }
        PageLayout::Continuous(_) => body_height + 2.0 * frame.margin_pt,
        PageLayout::Screen(page) => page
            .page_height_pt()
            .max(body_height + 2.0 * frame.margin_pt),
    }
}

/// How wide a page holding `systems` is. A screen page is as wide as the
/// preview, or as wide as its widest system when a measure is too wide for
/// the screen, so nothing is cut off; the preview then shrinks the page to
/// fit, as it does a page taller than the screen. Paged and continuous pages
/// keep their width.
pub(super) fn page_width_pt(
    systems: &[Vec<crate::compiler::types::MeasureBlock>],
    page_layout: PageLayout,
    config: &RenderConfig,
) -> f32 {
    let width_pt = page_layout.width_pt();
    if !matches!(page_layout, PageLayout::Screen(_)) {
        return width_pt;
    }
    let margins_pt = width_pt - config.page_frame().usable_width_pt(width_pt);
    systems
        .iter()
        .map(|system| {
            super::build_measure_column_layout(system, config)
                .iter()
                .map(|measure| measure.rod_pt)
                .sum::<f32>()
                + part_label_width_pt(system, config)
                + margins_pt
        })
        .fold(width_pt, f32::max)
}
