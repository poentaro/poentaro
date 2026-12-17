---
title: Playing a clicked measure plays the copy of the repeated section that was clicked
author: Wongjiahau
date: 2026-12-17
branch: fix/play-clicked-occurrence
cost: { minutes: 30, tokens: 545312 }
id: l-c2f7132e
scope: repo
status: active
src: agent
touches:
  - web/src/components/performedRange.ts
  - src/midi/navigation/range.rs
  - src/audio_source/measure_range_selection.rs
---

## Decided
Expanded order draws a repeated section once per sequence entry, but all copies share the written note and measure numbers. So every click target also names its sequence entry, and the selection remembers the first and last occurrence it was made on, separately from the selected cells. Play Selection plays that occurrence with its WITH/WITHOUT/ONLY.

## Tried and ruled out
Adding the occurrence to the selected note cells: the editor selection is by written text, which is the same for all copies.

## Watch out
A selection made in the editor has no occurrence and plays as written. An alternative line (`s.2`) sounds under its part's name once a sequence entry plays it, so enabled tracks must be mapped to the base name.

In the code: `web/src/components/performedRange.ts`, `clip_within_entries` in `src/midi/navigation/range.rs`, `sounding_tracks` in `src/audio_source/measure_range_selection.rs`.
