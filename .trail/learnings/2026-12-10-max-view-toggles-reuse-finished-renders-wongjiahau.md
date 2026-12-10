---
title: "Max view toggles reuse finished renders kept on the page, because copying pages from the worker costs as much as rendering them"
author: Wongjiahau
date: 2026-12-10
branch: perf/max-view-pane-toggle
cost: { minutes: 34, tokens: 407495 }
id: l-fba40e56
scope: repo
status: active
src: agent
touches:
  - ARCHITECTURE.md
  - web/e2e/features/preview-max-view.feature
  - web/e2e/features/steps/preview-max-view.steps.ts
  - web/src/components/AppWorkspace.tsx
  - web/src/hooks/previewPagesWidth.test.ts
  - web/src/hooks/previewPagesWidth.ts
  - web/src/hooks/renderResultCache.test.ts
  - web/src/hooks/renderResultCache.ts
  - web/src/hooks/usePoentaroWorkerActions.ts
  - web/src/hooks/usePoentaroWorkerMessageHandler.ts
---

## Decided
Hiding or showing the editor in max view asks for the new width on the click (the editor's whole width moves to or from the preview), and reuses renders kept on the page. Once edits pause, the width the other toggle would give is rendered ahead. Click to new layout on band/振雙翅出塵園 went from 0.7-1.2 s to ~65 ms.

## Tried and ruled out
Caching renders inside the worker: a cache hit still took ~90 ms to reach the page, the same as a fresh render, because copying the SVG documents from the worker to the page (structured clone) is most of the cost. The cache had to live on the page.

## Watch out
Measure toggles from the button's own click event (a capture listener in the page), not from the test runner's timeline: starting a CDP profiler before the click added hundreds of ms and hid the gain. On production the lag is only visible with your score's size; small demo scores toggle fast either way.

In the code:
web/src/hooks/previewPagesWidth.ts (width a toggle gives), web/src/hooks/renderResultCache.ts (page-side cache, 3 renders)
prefetchRender message, queued apart from render in web/src/worker/renderMessageHandlers.ts
e2e: preview-max-view.feature "as soon as the editor hides" (limit 250 ms, the pane's slide)
PR #364
