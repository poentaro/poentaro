---
title: "Rendering max view ahead for the editor toggle made the preview laggier, so it was reverted"
author: Wongjiahau
date: 2026-12-10
branch: revert/max-view-toggle-prefetch
cost: { minutes: 2, tokens: 35231 }
id: l-c2181456
scope: repo
status: active
src: agent
touches:
  - ARCHITECTURE.md
  - web/e2e/features/preview-max-view.feature
  - web/e2e/features/steps/preview-max-view.steps.ts
  - web/src/components/AppWorkspace.tsx
  - web/src/hooks/usePoentaroWorkerActions.ts
  - web/src/hooks/usePoentaroWorkerMessageHandler.ts
---

## Tried and ruled out
- PR #364 rendered max view at the other editor width 800 ms after every edit pause, cached the newest three renders on the page, and showed the guessed width on the toggle click. The user felt hover highlighting and the editor toggle get noticeably laggier, so it was reverted.
- Likely causes, read from the diff and not profiled: the background render shares the single worker with caret/selection highlight renders and copies every page back to the main thread; the cached pages are swapped in during the editor's 250 ms slide; the guessed width (old width + editor contentRect width) misses padding/divider, so the settled width misses the cache and renders again. One toggle could cost three full renders instead of one.

## Decided
- Go after the root cause instead: the preview's DOM size (node count of the rendered SVG pages), which makes every page swap and hover repaint expensive.

## Watch out
- A speed-up that adds work elsewhere (background renders, extra page copies) needs measuring under typing and hovering, not only the one interaction it targets.

In the code: reverted a7a16f9e (`renderResultCache.ts`, `previewPagesWidth.ts`, `prefetchRender` worker message, `PREFETCH_IDLE_MS`).
