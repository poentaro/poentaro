---
title: "Any saved render must be thrown away when the layout fonts arrive, or overlapping lyrics come back"
author: Wongjiahau
date: 2026-12-10
branch: perf/max-view-pane-toggle
cost: { minutes: 10, tokens: 56176 }
id: l-0ce670a7
scope: repo
status: active
src: agent
touches:
  - web/src/hooks/renderResultCache.test.ts
  - web/src/hooks/renderResultCache.ts
  - web/src/hooks/usePoentaroWorkerActions.ts
  - web/src/hooks/usePoentaroWorkerRenderRequests.ts
  - web/vite.config.ts
---

## Decided
Renders made before the worker has its layout fonts estimate text widths, so Chinese lyric syllables overlap. The fonts' arrival clears every saved render (kept or still awaited) and renders again. Before this, nothing re-rendered on arrival; the bad first layout only went away at the next keystroke or toggle.

## Watch out
Anything that reuses a render (a cache, a prefetch) must treat "layout fonts loaded" as part of what shapes the render. To check, compare lyric text x positions of a reused layout with a fresh render made after the fonts load.
A local production build served from its own outDir has no fonts: the font copy step always writes to web/dist/fonts, so copy that folder in or every font falls back to sans.

In the code:
layoutFontsLoaded (fontBytes !== null) in the render request hook; RenderResultCache.clear()
worker: applyCoreFontsWhenReady sets layout fonts; renders never wait for them
copyFontsPlugin in web/vite.config.ts hardcodes dist/fonts
PR #364
