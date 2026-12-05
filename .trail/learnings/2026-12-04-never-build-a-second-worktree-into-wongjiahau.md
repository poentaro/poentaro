---
title: "Never build a second worktree into another worktree's cargo target folder"
author: Wongjiahau
date: 2026-12-04
branch: feat/staff-playback-cursor
cost: { minutes: 1, tokens: 1692 }
id: l-5f4af8ce
scope: repo
status: active
src: agent
touches:
  - ARCHITECTURE.md
  - crates/poentaro-wasm/src/component/guest_range_edits.rs
  - crates/poentaro-wasm/src/component/render_and_generate_conversion.rs
  - crates/poentaro-wasm/src/note_selection_trim_tests.rs
  - crates/poentaro-wasm/src/responses_wav.rs
  - crates/poentaro-wasm/src/types_export.rs
  - crates/poentaro-wasm/wit/world.wit
  - src/midi/mod.rs
  - src/midi/rhythm_preview_cursors.rs
  - src/midi/tests_note_timing_measures.rs
---

## Decided
Give each worktree its own cargo target folder. A throwaway worktree must never point CARGO_TARGET_DIR at another worktree's target, even to save a rebuild.

## Tried and ruled out
- Building a temporary master worktree into the feature worktree's target to compare wasm builds. Build scripts and include_bytes record absolute paths. Once the temporary worktree was deleted, the feature worktree's pre-commit hook failed: poentaro-protocol couldn't read its schemas, and the fonts couldn't be read from the deleted path.

## Watch out
- Recovering takes `cargo clean -p <pkg>` for every workspace package, for each profile and target: the host debug and release builds, and `--profile release-wasm --target wasm32-unknown-unknown`. Deleting only the build-script output folders isn't enough.

In the code:
- packages: poentaro, poentaro-wasm, poentaro-protocol, live-share-worker, poentaro-singer-wasm
- symptom: "cannot read `protocol.protocol.anyx`" / "couldn't read `.../fonts/...ttf`" pointing at a removed worktree path
