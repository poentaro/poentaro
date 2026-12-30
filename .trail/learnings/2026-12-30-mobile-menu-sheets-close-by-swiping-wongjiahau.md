---
title: "Mobile menu sheets close by swiping their rows using the sheet library's own drag handling, with no custom touch code"
author: Wongjiahau
date: 2026-12-30
branch: issue-443
cost: { minutes: 25, tokens: 184462 }
id: l-490ea52a
scope: repo
status: active
src: agent
touches:
  - web/e2e/features/mobile-workspace.feature
  - web/e2e/features/steps/mobile-menu-sheet.steps.ts
  - web/e2e/touchHelpers.ts
  - web/src/components/ResponsiveMenu.css
  - web/src/components/ResponsiveMenu.tsx
---

## Decided
Every mobile menu sheet has a Close button, and on touchscreens its rows can be swiped down to close it. The library already lets a long list scroll first and drags the sheet only from the top. Mouse users can't drag by the rows, because a drag that ends on a row would also click it.

## Tried and ruled out
A custom touchmove listener that blocked native scrolling at the top of the list. In Chromium touch emulation, slow drags behaved the same with and without it, so it was removed. Not tested on a real iPhone.

## Watch out
- A touch swipe in a test keeps scrolling after the finger lifts, so swiping back the same distance does not return to the exact top. Set the scroll position directly when a test needs the top.
- The sheet ignores drags for the first 500 ms after opening, and briefly after a scroll.
- Opening a menu before the requested score has loaded swaps its rows mid-drag and cancels the gesture. It looks like a drag bug but isn't.

In the code: `web/src/components/ResponsiveMenu.tsx` (`data-vaul-no-drag` unless `(pointer: coarse)`), `web/e2e/touchHelpers.ts`, `web/e2e/features/steps/mobile-menu-sheet.steps.ts`.
