---
title: "With no measure cap, a system takes only as many measures as fit at twice their minimum width"
author: Wongjiahau
date: 2026-11-30
branch: feat/unlimited-measures-per-system
cost: { minutes: 44, tokens: 130837 }
id: l-c45708ef
scope: repo
status: active
src: agent
touches:
  - ".github/pr-previews/218/after.png"
  - ".github/pr-previews/218/before.png"
  - crates/poentaro-grammar/poentaro.grammar.anyx
  - crates/poentaro-grammar/src/generated.rs
  - crates/poentaro-grammar/src/lib.rs
  - crates/poentaro-wasm/src/component/metadata_fields_conversion.rs
  - crates/poentaro-wasm/wit/world.wit
  - demo/18-dynamics.poentaro
  - src/ast/grouped.rs
  - src/ast/grouped_text_style.rs
---

## Decided
`max measures per system` is unlimited when unset (issue #223). "Unlimited" is written only by leaving the key unset; there is no keyword. Without a cap, a system takes another measure only while the measures' minimum widths (rods) fit in half the page width. A score that sets a cap keeps the old rule (rods against the full width), so existing capped scores lay out exactly as before.

## Tried and ruled out
- Packing uncapped systems to the bare rods against the full page width: short bars (2/4, two quarter notes) crammed 12 to a line, note against note, with no room between them.

## Watch out
- A preset can't lift a cap that `metadata` sets, since an unset preset field inherits from `metadata`.
- The first measure carrying the key/tempo/time-signature line has a wide rod, so the first system often holds fewer measures than later ones. This predates the change.

In the code:
- `UNCAPPED_ROD_STRETCH = 2.0` and `pack_into_systems` in `src/grid_layout/layout_systems.rs`
- `RenderConfig::max_measures_per_system: Option<u32>`
