---
title: "Scroll view is drawn as one page per system, while the exported video keeps one uncut sheet"
author: Wongjiahau
date: 2026-12-17
branch: perf/scroll-view-systems
cost: { minutes: 3, tokens: 47410 }
id: l-6c7dc3a0
scope: repo
status: active
src: agent
touches:
  - src/grid_layout/page_layout.rs
  - src/grid_layout/layout_page_heights.rs
  - src/video/mod.rs
  - web/src/preview.css
---

## Decided
Scroll view hands the browser one small SVG per system, stacked with no gap, instead of one SVG for the whole score. With a single huge SVG, hovering a note or moving the caret repainted the entire score, because neither React's per-page memo nor the browser could skip any of it. The owner tried it on a 29-system band score and found it much faster.

The exported video asks for the sheet uncut, because it takes one page and scrolls along it.

## Tried and ruled out
- Micro-optimising the single SVG: the owner asked for a structural change instead.
- Dropping features from Scroll view: not needed once it was cut per system.

## Watch out
- Anything that takes only the first page of a continuous layout must ask for the uncut sheet, or it silently gets only the first system. The video export landed on master while this was on a branch; the two merged without a text conflict but would have cut every video to one system.
- Headless Chromium showed much cheaper hovers but nearly the same total scroll time, so judge scrolling by trying it.
- The staff view is still one large SVG, since Verovio draws it.

In the code: `SheetCuts::PerSystem` / `SheetCuts::Uncut` on `ContinuousPage`; `content-visibility: auto` in `preview.css` skips systems out of view.
