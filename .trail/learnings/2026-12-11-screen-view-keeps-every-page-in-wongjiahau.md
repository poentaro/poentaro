---
title: "Screen view keeps every page in the DOM and hides all but one, instead of mounting only the page on show"
author: Wongjiahau
date: 2026-12-11
branch: feat/screen-view-pages
cost: { minutes: 18, tokens: 170680 }
id: l-7454f4ed
scope: repo
status: active
src: agent
touches:
  - src/grid_layout/page_layout.rs
---

## Decided
- Screen view (formerly Max view) lays the score out on pages the size of the preview and shows one at a time. The other pages stay in the DOM with the `hidden` attribute, so the browser skips their style, layout and paint.
- Selection, reveal, highlight and playback code all look up hit targets and elements across every page. Keeping hidden pages in the DOM lets that code work unchanged: a reveal finds its element on a hidden page and turns to that page (`showPageOf`) before scrolling.
- Max view is replaced, not kept beside Screen view as a third option. The old stored value `max` still opens Screen view.
- Arrow and Page Up/Down keys turn pages, because Bluetooth page-turn pedals send them. Keys typed in the editor or an input don't.

## Tried and ruled out
- Mounting only the visible page: the cross-page selection and reveal code would need rewriting to work from data, and e2e can't find targets on a page that isn't built (the same reason PR #332 kept every page's hit-target scaffolding).

## Watch out
- On a phone a 10-part score fits one system per page (振雙翅出塵園: 66 pages at 390×844). That is the system's height, not a bug.
- Opening the caret's selection controls shrinks the preview, which re-renders with more pages. Tests that read the page count must re-read it.

In the code: `PageLayout::Screen(ScreenPage)` in `src/grid_layout/page_layout.rs`, WIT `page-layout.screen`, `web/src/components/useScreenPages.ts`, `PageTurnBar.tsx`, `PreviewPages.tsx` `visiblePage`, `web/e2e/features/preview-screen-view.feature`.
