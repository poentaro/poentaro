---
title: "Measure a multi-measure rest's margins from the drawn bar lines, not from its grid columns"
author: Wongjiahau
date: 2026-12-22
branch: issue-400
cost: { minutes: 7, tokens: 149703 }
id: l-80d9b912
scope: repo
status: active
src: agent
touches:
  - src/coordinate_resolver/rest_run.rs
  - src/grid_layout/layout.rs
---

## Decided
The rest bar keeps the notes padding away from the bar line actually drawn on each side (issue #400). A bar line is drawn at the left edge of its column when it opens a system, centered between measures, and at the right edge when it closes a system, and that column's width varies. Equal insets from the rest's own columns therefore gave unequal margins.

The rest element carries where its enclosing bar lines sit, because only the first row of a system holds the bar line elements and other rows can't look them up.

## Tried and ruled out
Keeping equal insets from the column span: the regression tests measured 6.2pt on the left against 0.6pt before a final bar line.

## Watch out
- Double and final bar lines draw extra strokes to the left of their anchor, so the right margin has to subtract that reach. The score's last bar line only becomes final late in layout, and the rest must be updated at the same point.
- The centered whole rest for an unwritten part has the same half-column inaccuracy at a system's first and last measure. It was left alone on purpose.

In the code: `EnclosingBarLines` in src/grid_layout/multi_measure_rest.rs, `resolve_multi_measure_rest` in src/coordinate_resolver/rest_run.rs, `leftmost_stroke_offset` in src/bar_line_metrics.rs, `mark_final_bar_line` in src/grid_layout/layout.rs.
