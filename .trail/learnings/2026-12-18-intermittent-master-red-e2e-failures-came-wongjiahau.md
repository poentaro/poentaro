---
title: "Intermittent master-red e2e failures came from a pixel drag and a tight timeout, not regressions"
author: Wongjiahau
date: 2026-12-18
branch: issue-420
cost: { minutes: 1, tokens: 1716 }
id: l-f11f3ccb
scope: repo
status: active
src: agent
touches:
  - web/e2e/features/steps/selection-octave-toolbar-selecting.steps.ts
---

## Decided
Master-red issues whose failing set comes and goes are CI-load flakes. Fix the test, then close the older master-red issues as stale.
- Octave toolbar scenarios set the selection through the Monaco API, not a pixel-coordinate mouse drag. On a busy runner the drag landed a character off and shifted the wrong notes.
- Cloud-backed features get a 60s timeout. They normally take 12–28s and reached 31–33s on a slow shard, while the worker answered every request with 200.

## Watch out
When one shard runs about 1.6× slower, every cloud scenario on it times out together. Compare per-test durations with a green run of the same shard before you suspect the code.

In the code: `selectPreciselyBetween` in `web/e2e/features/steps/selection-octave-toolbar-selecting.steps.ts`; `@timeout:60_000` on `web/e2e/features/files-cloud-backend.feature`, `folder-share-viewer.feature`, `lazy-file-text.feature` and `import-shared-file-cloud.feature`. PR #433, issues #420/#404/#398/#387.
