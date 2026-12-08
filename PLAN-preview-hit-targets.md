# Preview hit targets as data, not SVG elements

## Why

A big score is slow to scroll and view. 振雙翅出塵園's preview has 34 pages
and 20,259 SVG elements, and 13k of them draw nothing:

| Element | Count | Purpose |
|---|---|---|
| `g[data-tag]` wrapping one rect | 6,492 | carries the `Tag` of the rect inside |
| `rect` playback-cursor-rect | 2,617 | one per note, filled while the note sounds |
| `rect` note-click-target | 2,617 | one per note, the note's click and hover area |
| `rect` lyric / lyric-click-target | 686 | playback and click area per syllable |
| other click-target rects | ~580 | measure, bar number, bar line, part label, lyric label |

The browser styles, lays out and hit-tests every one of them, on every page,
whether or not it is on screen.

## Decided

1. **Rust returns hit targets as data.** `svg-document` gains
   `hit-targets: list<hit-target>`: `{ x, y, width, height, role, tag }` in
   paint order. `role` is a WIT `enum hit-target-role` (the old
   `data-variant` of the rect), `tag` the existing WIT `tag`. The split
   happens where the wasm crate flattens a page (`svg_flatten.rs`): a
   single-rect `Group` whose rect is a playback cursor or a click target
   becomes a hit target instead of elements. Visible rects (section label
   box, measure/error highlights) stay elements. The exported SVG/PDF is
   unchanged.
2. **The web hit-tests against the data.** `previewHitTargets.ts` keeps each
   page's targets (set from `PreviewPages`), maps a client point into the
   page's SVG coordinates, and returns the targets under it, topmost first:
   the same answer `elementsFromPoint` + `closest('[data-tag]')` gave.
   Every `elementFromPoint`/`querySelectorAll(rect…)` site goes through it.
3. **Only what is lit gets an element.** Each page has one overlay `<g>`.
   Hover, note/lyric range selection, the pending anchor, label fills and the
   playback cursor paint into it as `<g data-tag …><rect data-variant …/></g>`,
   the same shape and attributes as before, so the fill CSS keeps working.
   `:hover` rules become a `data-hovered` flag set from `mousemove`
   (`previewHover.ts`); the pointer cursor is set the same way.
4. **e2e clicks targets by position.** `e2e/previewTargets.ts` finds a target
   from the page's hit-target list (exposed on each page's `<svg>` as the
   `poentaroHitTargets` property) and clicks or hovers its centre. Lit state
   is asserted on the overlay elements (`expectLit`).

## Tried and ruled out

- Building scaffolding only for pages near the viewport: cross-page
  selection, reveal and highlight code reads every page's targets, and e2e
  locators can't reach an element that doesn't exist yet.
- Merging the playback cursor rect into the click target: saves a third, but
  the two have different geometry (the cursor spans the note's whole
  duration).

## Scenarios

`web/e2e/features/preview-hit-targets.feature`:

```gherkin
@smoke
Feature: The preview draws no invisible hit targets

  Background:
    Given the hit-targets score with four notes is open

  Scenario: A note has no hidden rects until it is lit
    Then the preview has no "note-click-target" element
    And the preview has no "playback-cursor-rect" element

  Scenario: Clicking a note still selects it
    When I click note 2 of the hit-targets score
    Then note 2 of the hit-targets score is drawn as selected
    And note 1 of the hit-targets score is not drawn as selected

  Scenario: Hovering a note shows the hover fill
    When I hover note 1 of the hit-targets score
    Then note 1 of the hit-targets score is drawn as hovered
    When I move the pointer off the preview
    Then no note is drawn as hovered
```

The existing selection, playback-cursor and click e2e features cover the
rest of the behaviour and must pass unchanged in meaning.
