---
title: "A blank second lyric line means silence on that repeat, and is fixed in the app rather than worked around in the score"
author: Wongjiahau
date: 2026-12-17
branch: fix/blank-alternative-lyric-line
cost: { minutes: 18, tokens: 129358 }
id: l-8f8a2a42
scope: repo
status: active
src: agent
touches:
  - ARCHITECTURE.md
  - src/ast/grouped.rs
  - src/ast/grouped_lyrics.rs
  - src/ast/parsed/mod.rs
  - src/combiner.rs
  - src/format_source.rs
  - src/format_source_tests.rs
  - src/grouper/empty_note_measures.rs
  - src/grouper/lyrics_pairing.rs
  - src/grouper/mod.rs
---

## Decided
- A written blank line counts as written, so picking it for a repeat plays no words. Only a line the measure doesn't write falls back to line 1. Whether a line was written has to be recorded while parsing, because afterwards a blank line and a missing one look the same.
- The formatter keeps every line of a part that has several in a measure, since lines are numbered by position and dropping one renumbers the rest.

## Tried and ruled out
- Swapping the score's lines so the blank one is line 1 and the first Intro picks line 2. It would have avoided the bug, but the user asked for a fix in the app, not a hack in the score.

## Watch out
- The command-line MIDI export plays the written order and ignores the sequence, so before and after look identical there. Check a repeat by expanding the order, or with the agent API's MIDI export, which follows the sequence. MIDI carries no words, so it can't show this bug at all.

In the code: `LyricsSlice::is_written`, `src/midi/navigation/chosen_lines.rs`, `removable_lines` in `src/format_source.rs`, `midi::expand_navigation`, `poentaro generate midi`, `export midi`.
