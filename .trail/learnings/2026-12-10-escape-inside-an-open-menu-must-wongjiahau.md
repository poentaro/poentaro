---
title: "Escape inside an open menu must reach the menu, not the preview's selection handler"
author: Wongjiahau
date: 2026-12-10
branch: fix/master-e2e
cost: { minutes: 10, tokens: 47595 }
id: l-6688099b
scope: repo
status: active
src: agent
touches:
  - web/src/components/usePreviewClickSelection.ts
  - web/e2e/features/collapse-editor.feature
  - web/e2e/features/steps/collapse-editor.steps.ts
  - web/e2e/features/section-jump-select.feature
  - web/e2e/features/sequence-jump-chain-highlight.feature
  - web/e2e/features/sequence-jump-toolbar-play.feature
  - web/e2e/features/sequence-jump-toolbar.feature
---

## Decided
- The preview's click-and-click Escape handler ignores Escape whose target is inside an open menu (`[role="menu"]`), so the menu closes itself.

## Watch out
- That handler listens on `document` in the capture phase and stops the event (to get ahead of Monaco). Any overlay that relies on Escape (menus, dialogs) never sees it while a selection anchor is pending.
- A modal Radix menu left open sets `pointer-events: none` on the page. In e2e this shows up as "<html> intercepts pointer events" and a click timeout on a later step, far from the cause.

In the code: `web/src/components/usePreviewClickSelection.ts` (`handleKeyDown`), `web/e2e/partMenuHelpers.ts` (`withPartsMenu` closes with Escape), PR #362.
