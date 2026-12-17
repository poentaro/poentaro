---
title: "Each system's part-label column fits its own labels, so the music's left edge is ragged on purpose"
author: Wongjiahau
date: 2026-12-17
branch: feat/auto-part-label-width
cost: { minutes: 5, tokens: 53174 }
id: l-d72fc834
scope: repo
status: active
replaces: l-7dac07dd
src: agent
touches:
  - ARCHITECTURE.md
  - crates/poentaro-wasm/src/component/metadata_fields_conversion.rs
  - crates/poentaro-wasm/wit/world.wit
  - demo/13-page-layout.poentaro
  - src/ast/grouped.rs
  - src/ast/grouped_text_style.rs
  - src/ast/parsed/metadata_access.rs
  - src/ast/parsed/metadata_keys.rs
  - src/ast/parsed/mod.rs
  - src/ast/parsed/preset.rs
---

## Decided
The owner wants as much music per line as possible, so each system's label column is only as wide as that system's widest label, joined labels like "S A" included. Bar lines at the left edge no longer line up between systems. That is intended, not a bug. The manual width setting is gone, from the grammar too.

## Tried and ruled out
One width for the whole score, set by its widest label: it kept the left edge aligned, but one wide joined label cost space in every system. Repacking systems after sizing the column also slowed rendering; counting each candidate system's own labels while packing needs no second pass.

## Watch out
Scores that still set the old width field report an error on that line until they are migrated. The owner chose to migrate production scores separately from the code change.

In the code: `part_label_width_pt` in src/grid_layout/part_label_width.rs; `overflows_with` in src/grid_layout/layout_systems.rs; the removed field was `part label width pt N`.
