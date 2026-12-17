use super::header_fit::fit_header_to_width;
use super::types::Header;
use std::borrow::Cow;

/// The page(s) a score is laid out on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PageLayout {
    /// Fixed-size pages, each holding as many systems as fit, with the
    /// score's own margins and a page number at the foot of each page. Print,
    /// export and the preview's default view use [`PageSize::A4`].
    Paged(PageSize),
    /// One endless sheet, as tall as the score, with no page number and only
    /// a thin margin around it. [`SheetCuts`] says whether it comes as one
    /// page or several. Scroll view, the input dialogs' previews and the
    /// exported video use it.
    Continuous(ContinuousPage),
    /// The preview's Screen view: pages the size of the preview, turned one
    /// at a time, each holding as many systems as fit. Like a continuous
    /// page, it has a thin margin, no page number and a header fitted to
    /// its width.
    Screen(ScreenPage),
}

impl PageLayout {
    pub const A4: PageLayout = PageLayout::Paged(PageSize::A4);

    pub fn width_pt(&self) -> f32 {
        match self {
            PageLayout::Paged(size) => size.width_pt,
            PageLayout::Continuous(page) => page.width_pt.max(MIN_CONTINUOUS_WIDTH_PT),
            PageLayout::Screen(page) => page.width_pt.max(MIN_CONTINUOUS_WIDTH_PT),
        }
    }

    /// The blank margin around the page's content: the score's own
    /// `page_margin_pt` on a fixed-size page, a thin fixed one on a
    /// continuous page, which sits flush in the preview with no page edge
    /// to keep content away from.
    pub fn margin_pt(&self, score_margin_pt: u32) -> u32 {
        match self {
            PageLayout::Paged(_) => score_margin_pt,
            PageLayout::Continuous(_) | PageLayout::Screen(_) => CONTINUOUS_MARGIN_PT,
        }
    }

    /// Whether the pages are cuts of one sheet, stacked with no gap.
    pub(crate) fn joins_pages(&self) -> bool {
        matches!(self, PageLayout::Continuous(_))
    }

    /// `header` as this layout shows it, `content_width_pt` wide: a fixed-size
    /// page keeps the score's own sizes, which print as written, while a
    /// continuous or screen page, often as narrow as a phone, shrinks the
    /// title and part legend to fit, and drops the running title from the
    /// pages after the first.
    pub(crate) fn fit_header<'a>(
        &self,
        header: &'a Header,
        content_width_pt: f32,
    ) -> Cow<'a, Header> {
        match self {
            PageLayout::Paged(_) => Cow::Borrowed(header),
            PageLayout::Continuous(_) | PageLayout::Screen(_) => Cow::Owned(Header {
                hide_running_title: true,
                ..fit_header_to_width(header, content_width_pt)
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width_pt: f32,
    pub height_pt: f32,
}

impl PageSize {
    pub const A4: PageSize = PageSize {
        width_pt: 595.0,
        height_pt: 842.0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContinuousPage {
    /// The width systems wrap to, normally the preview's own width.
    pub width_pt: f32,
    pub cuts: SheetCuts,
}

/// Where a continuous sheet is cut into pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetCuts {
    /// A page per system. The pages stack flush, so the cuts don't show.
    /// Redrawing one system then leaves the others alone, and a browser can
    /// skip those out of view.
    PerSystem,
    /// The whole sheet is one page.
    Uncut,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenPage {
    /// The width systems wrap to: the preview's own width.
    pub width_pt: f32,
    /// The height a page fills before the next one starts: the preview's
    /// own height. A system taller than this gets a page of its own, as
    /// tall as the system.
    pub height_pt: f32,
}

impl ScreenPage {
    /// The page's height, no shorter than [`MIN_SCREEN_HEIGHT_PT`].
    pub(crate) fn page_height_pt(&self) -> f32 {
        self.height_pt.max(MIN_SCREEN_HEIGHT_PT)
    }
}

/// The shortest a screen page gets, so a tiny preview still fits a system
/// or two on each page instead of one per page.
const MIN_SCREEN_HEIGHT_PT: f32 = 160.0;

/// A continuous or screen page's margin on every side.
const CONTINUOUS_MARGIN_PT: u32 = 8;

/// The narrowest a continuous page gets, so a collapsed or tiny preview
/// still leaves room for the part labels and a measure.
const MIN_CONTINUOUS_WIDTH_PT: f32 = 160.0;
