---
title: "Test expanded-order layout against the same music written out, not a fixed line count"
author: Wongjiahau
date: 2026-12-05
branch: fix/expanded-order-section-breaks
cost: { minutes: 7, tokens: 79132 }
id: l-c994500d
scope: repo
status: active
src: agent
touches:
  - src/document_render_order.rs
  - src/tests/render.rs
  - src/tests/tests_render_expanded_order_packing.rs
  - src/grid_layout/layout_systems.rs
---

## Decided
The test that expanded order packs systems well compares it with the same music written out in playing order, at both A4 and phone width. It doesn't assert a fixed number of systems.

## Tried and ruled out
Asserting "the whole short sequence fits on one A4 system" failed even after the fix. Without `max measures per system`, the packer fits measures into half the usable width (they are stretched afterwards), and a section label or key/tempo directive widens its measure. Line counts are hard to predict by hand.

## Watch out
- Expanded order used to force a new system at every section label, and to restate an unchanged key/tempo/time whenever the sequence came back to a section. Both made phone-width layouts much looser than written order.
- A web check built with a cargo target shared across worktrees can load another worktree's wasm. Use a per-worktree `CARGO_TARGET_DIR` when screenshotting a Rust change.

In the code: `ScoreOrder::expand` in src/document_render_order.rs; src/tests/tests_render_expanded_order_packing.rs; `UNCAPPED_ROD_STRETCH` in src/grid_layout/layout_systems.rs.
