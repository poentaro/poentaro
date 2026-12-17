---
title: "The preview draws again once the fonts load, because the first draw only guesses text widths"
author: Wongjiahau
date: 2026-12-17
branch: feat/auto-part-label-width
cost: { minutes: 12, tokens: 102045 }
id: l-87821c63
scope: repo
status: active
src: agent
touches:
  - ARCHITECTURE.md
  - crates/poentaro-grammar/poentaro.grammar.anyx
  - crates/poentaro-grammar/src/generated.rs
  - crates/poentaro-grammar/src/lib.rs
  - src/ast/grouped.rs
  - src/compositor/types.rs
  - src/coordinate_resolver/tests.rs
  - src/coordinate_resolver/tests_bar_number_click_target.rs
  - src/coordinate_resolver/tests_basic_resolve.rs
  - src/coordinate_resolver/tests_directive_line_gap.rs
---

## Decided
The first preview can render before the fonts arrive, spacing text by a rough guess of 0.6 em per character. The worker now repeats its latest render when the fonts land. Without that, a score nobody edits (such as a shared one) kept the guessed spacing, and Chinese part labels crossed the bar line.

## Tried and ruled out
- Loosening the browser test that caught a 0.68 px shift: the shift was the wrong first layout, not rounding.
- Holding the first render until the fonts load: a slow or failed fetch would leave no preview at all.

## Watch out
Browser tests that record a position must first wait for the asset loading banner to go, or they compare the guessed layout with the real one. Command-line renders have the fonts built in, so they never show this.

In the code: `rerunLatest` in web/src/worker/latestOnly.ts; `applyCoreFontsWhenReady` in web/src/worker/poentaro.worker.ts; `FALLBACK_ADVANCE_WIDTH_RATIO` in src/font_metrics.
