---
title: The part-label column sizes itself to the widest label; there is no width setting
author: Wongjiahau
date: 2026-12-17
branch: feat/auto-part-label-width
cost: { minutes: 16, tokens: 211349 }
id: l-7dac07dd
scope: repo
status: active
src: agent
---

## Decided
The owner was tired of tuning the width by hand, so the column is as narrow as the widest label the score draws, joined labels like "S A" included, and the same width in every system. Old scores that still set the width keep parsing, but it has no effect.

## Tried and ruled out
Repacking the systems after narrowing the column: it packed a 300-measure score twice and slowed rendering by about half in a debug build, only to sometimes fit one more measure in a few extra points. Systems are packed once beside the widest possible label, then the column narrows.

## Watch out
Don't remove the retired field from the grammar, or existing scores that set it stop parsing.

In the code: `pack_beside_part_labels` in src/grid_layout/part_label_width.rs; `part label width pt` in poentaro.grammar.anyx.
