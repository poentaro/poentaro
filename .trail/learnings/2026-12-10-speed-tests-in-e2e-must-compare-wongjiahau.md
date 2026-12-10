---
title: "Speed tests in e2e must compare against the old code's minimum delay, not a fixed time for the page to finish drawing"
author: Wongjiahau
date: 2026-12-10
branch: perf/max-view-pane-toggle
cost: { minutes: 7, tokens: 36033 }
id: l-1ed8ed1c
scope: repo
status: active
src: agent
touches:
  - web/e2e/features/steps/preview-max-view.steps.ts
---

## Decided
The max-view toggle scenario asserts that the new width is asked for (or shown) sooner than the old code ever could: the old path could not request a layout before the editor's slide (250 ms) plus the width settle (150 ms). It records render requests from the page and the page's viewBox each frame, and takes the earliest at the final width.

## Tried and ruled out
Asserting the new layout is drawn within the 250 ms slide: it passed locally (~65 ms) and in PR CI, then failed in the merge queue at 510-600 ms on a slower runner, which kicked the PR out of the queue.

## Watch out
Wrapping Worker.prototype.postMessage in a typed step fails tsc, because postMessage is overloaded and .call picks one overload. Call the original with Reflect.apply(post, this, [message, options]).
Pitch-entry and hover @smoke tests run 14-20 s locally against a 15 s step limit, so a slow queue runner can fail them too; they passed on rerun.

In the code:
web/e2e/features/steps/preview-max-view.steps.ts (SLIDE_THEN_SETTLE_MS = 250 + 150)
useElementWidth SETTLE_MS = 150; .pane--collapsible transition 0.25s
PR #364
