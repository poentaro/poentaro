---
title: "The staff view's playback cursor follows the measure the latest sounding note started in"
author: Wongjiahau
date: 2026-12-04
branch: feat/staff-playback-cursor
cost: { minutes: 1, tokens: 1554 }
id: l-6b364a29
scope: repo
status: active
src: agent
touches:
  - ".github/pr-previews/300/after.png"
  - ".github/pr-previews/300/before.png"
  - src/midi/timing_note_timings.rs
  - web/src/components/playbackCursorPosition.ts
---

## Decided
Each note timing carries the written measure it starts in. The staff view highlights the measure of the latest-starting note that is still sounding. This reuses the note timings that already reach the preview, so no new data has to be passed from the worker to the preview.

## Tried and ruled out
- A separate list of per-measure timings: correct for every case, but it needs new plumbing through the worker messages, the worker state, App, AppWorkspace and Preview (about 40 places that pass note timings along). It was dropped for the first version.

## Watch out
- If every part holds a tie across a bar line, or every part is in a merged multi-measure rest, the highlight stays on the earlier measure until a new note starts. Per-measure timings would fix this.
- Locally, the Playwright run's app hit a wasm `unreachable` panic as it loaded, and every staff and numbered e2e test failed. The same code ran fine on a Vite server started by hand on its own port, and CI passed. The cause was not found. Check the code on a server you start yourself before suspecting it.
- Production (poentaro.pages.dev) runs master, so it works as the "before" for PR screenshots. Load it with the same localStorage fixture.

In the code:
- NoteTiming.measure_index (src/midi/timing_note_timings.rs), WIT record note-timing measure-index
- resolveActiveMeasure (web/src/components/playbackCursorPosition.ts), useStaffPlaybackCursor, applyStaffPlaybackCursor
