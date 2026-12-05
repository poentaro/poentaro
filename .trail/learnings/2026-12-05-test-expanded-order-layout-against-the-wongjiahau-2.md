---
title: "Test expanded-order layout against the same music written out, not a fixed line count"
author: Wongjiahau
date: 2026-12-05
branch: fix/expanded-order-section-breaks
cost: { minutes: 2, tokens: 9794 }
id: l-bd51e346
scope: repo
status: active
replaces: l-c994500d
src: agent
touches:
  - ".github/pr-previews/315/after.png"
  - ".github/pr-previews/315/before.png"
  - src/document_render_order.rs
  - src/tests/render.rs
  - src/tests/tests_render_expanded_order_packing.rs
  - src/tests/tests_render_expanded_tie.rs
---

## Decided
The test that expanded order packs systems well compares it with the same music written out in playing order, at both A4 and phone width. It doesn't assert a fixed number of systems.

## Tried and ruled out
Asserting a fixed system count for a short sequence: a section label or key/tempo directive widens its measure, and the packing rule has changed before (#313 dropped the "half the width" rule), so hand-predicted line counts break.

## Watch out
- Expanded order used to force a new system at every section label, and to restate an unchanged key/tempo/time whenever the sequence came back to a section. Tests that need a system break inside expanded order must now force one (e.g. `max measures per system 1`).
- A web check built with a cargo target shared across worktrees can load another worktree's wasm, or fail on fonts from a deleted worktree. Use a per-worktree `CARGO_TARGET_DIR`.

In the code: `ScoreOrder::expand` in src/document_render_order.rs; src/tests/tests_render_expanded_order_packing.rs; src/tests/tests_render_expanded_tie.rs.
