---
title: "Playback scrolls to the cursors in the playing measure, not to every lit cursor"
author: Wongjiahau
date: 2026-12-17
branch: fix/playback-scroll-all-playheads
cost: { minutes: 1, tokens: 5704 }
id: l-8d1a06fe
scope: repo
status: active
src: agent
---

## Decided
Playback scrolls so every part's cursor in the measure being played shows or, when they can't all fit, as many as possible. It scrolls only when that would show more than now. The old rule checked the first part's cursor alone, so lower parts stayed cut off.

In the code: `cursorsInMeasure` and `scrollDistanceToShowMost` in `web/src/components/playbackCursorReveal.ts`.

## Tried and ruled out
- Counting every lit cursor: a note tied across measures lights all its measures at once, on systems already played or still to come. On a 10-part band score, playback jumped back to the previous system because more tied cursors fit there.

## Watch out
- When every part is holding a tie across a bar line, the playing measure is still the one the ties began in, so the scroll waits for the next new note.
