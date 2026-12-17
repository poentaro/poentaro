---
title: A merge conflict caused only by format-on-save is retried with all versions formatted
author: Wongjiahau
date: 2026-12-17
branch: editor-format-on-save
cost: { minutes: 5, tokens: 127681 }
id: l-a0341b22
scope: repo
status: active
src: agent
touches:
  - crates/poentaro-wasm/src/component/guest_outbox.rs
---

## Decided
Keyboard save now formats the score, which can touch lines the user never edited. If another device changed a neighbouring line, the line-based merge reported a conflict the user did not cause. When the texts as written conflict, the merge is tried again with base, mine and theirs all formatted the same way; if that still conflicts, the user sees their original text.

## Tried and ruled out
Changing the test document to be already formatted: it would hide a real regression for any score that was never formatted.

## Watch out
A trailing newline added at the end of the file is enough to trigger the conflict when the other edit is on the last note line.

In the code: `merge_three_way` in `crates/poentaro-wasm/src/component/guest_outbox.rs`; the e2e scenario is "D2 Edits on different lines merge without asking".
