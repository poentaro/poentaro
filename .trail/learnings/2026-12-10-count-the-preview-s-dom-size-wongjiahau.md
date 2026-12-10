---
title: "Count the preview's DOM size in the browser, not from the CLI's SVG export"
author: Wongjiahau
date: 2026-12-10
branch: revert/max-view-toggle-prefetch
cost: { minutes: 4, tokens: 96513 }
id: l-05662567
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

## Watch out
- The CLI's `generate svg` export still draws every click, hover and playback area as a transparent rect inside its own group. The web preview gets those areas as data instead (since PR #332). So element counts from exported SVGs overstate the preview's DOM size: 振雙翅出塵園 exports 14,418 elements, but the preview drew 7,959 after #332.
- What's left in the preview is mostly visible ink: ~3,400 text, ~1,000 dot circles, ~880 lines, ~100 tie or slur paths.

## Decided
- The next lever for DOM cost is letting the browser skip off-screen pages (`content-visibility: auto`), then moving the five repeated text attributes into CSS. Profile hover and the editor toggle in a real browser first, to confirm layout and paint still dominate.

In the code: `poentaro generate svg`, `web/src/components/previewHover.ts`, `web/src/components/previewHitTargets.ts`. The score is `band/振雙翅出塵園.poentaro` in the files table.
