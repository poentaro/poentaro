---
title: "Browser tests that check what an edit redraws must first wait for the fonts, because the preview draws twice on load"
author: Wongjiahau
date: 2026-12-17
branch: perf/scroll-view-systems
cost: { minutes: 14, tokens: 52337 }
id: l-949445b7
scope: repo
status: active
src: agent
touches:
  - web/e2e/features/steps/preview-screen-view.steps.ts
  - web/e2e/assetLoadingHelpers.ts
---

## Decided
A test that watches which systems are redrawn waits for the asset loading banner to go, then for one second with no redraw, and only then edits. The preview draws once with estimated text widths before its fonts load, then redraws every system with the real widths. On a slow CI runner that second draw landed while the test was watching, so the edit seemed to redraw all 20 systems. Once settled, an edit redraws only one.

## Tried and ruled out
- Treating it as a CI flake: it failed on all five passes there while passing locally.
- Slowing the browser's CPU to reproduce it: this did not show the extra redraw. Delaying the font downloads did.
- A long font delay (2 s): the old test passed, because it finished before the fonts landed. 100 ms reproduced CI's failure exactly.

## Watch out
- The banner going is not enough alone: the redraw arrives shortly after it.
- A local preview build that signs you in ignores scores seeded into browser storage and opens a demo instead, whose edits don't redraw. Probe against the test server.

In the code: `waitForAssetLoadingBannerGone`, then the `toPass` loop in the "I mark every system the preview has drawn" step; delay fonts with `page.route(/\/fonts\/.*\.(ttf|otf)/, ...)`.
