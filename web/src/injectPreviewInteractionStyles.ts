import {
  DATA_RANGE_ACTIVE_FLAG,
  rectVariantSelector,
  SECTION_SELECTED_ATTRIBUTE,
  tagSelector,
  variantSelector,
} from './dataAttributes'

// The hover/selection fills painted onto the preview SVG's click-target
// rects. These selectors name `data-tag`/`data-variant` values that are
// jco-generated WIT types, so they're built here from the typed selector
// helpers instead of being hand-typed in a plain CSS file, where a renamed
// WIT case would compile clean and silently match nothing.

/** Set on the lit group of the hit target under the pointer
 * (`usePreviewHover`); hit targets are data, so CSS `:hover` can't see them. */
export const HOVERED = 'data-hovered'

const HOVER_FILL = 'rgba(100, 160, 255, 0.2)'
const SELECTED_FILL = 'rgba(37, 99, 235, 0.25)'
const LABEL_ACTIVE_FILL = 'rgba(37, 99, 235, 0.12)'

interface FillRule {
  selectors: string[]
  fill: string
}

const PREVIEW_INTERACTION_RULES: FillRule[] = [
  {
    selectors: [
      `.preview-page svg g${tagSelector('section-label')}:hover > ${rectVariantSelector('section-label-background')}`,
    ],
    fill: HOVER_FILL,
  },
  {
    selectors: [
      `.preview-page svg g${tagSelector('section-label')}[${SECTION_SELECTED_ATTRIBUTE}] > ${rectVariantSelector('section-label-background')}`,
    ],
    fill: SELECTED_FILL,
  },
  {
    selectors: [
      `g${tagSelector('note')}[${HOVERED}] > ${rectVariantSelector('note-click-target')}`,
    ],
    fill: HOVER_FILL,
  },
  {
    selectors: [
      `g${tagSelector('lyric')}[${HOVERED}] > ${rectVariantSelector('lyric-click-target')}`,
    ],
    fill: HOVER_FILL,
  },
  {
    selectors: [
      `g${tagSelector('bar-number')}[${HOVERED}] > ${rectVariantSelector('bar-number-click-target')}`,
    ],
    fill: HOVER_FILL,
  },
  {
    selectors: [
      `g${tagSelector('bar-line')}[${HOVERED}] > ${rectVariantSelector('bar-line-click-target')}`,
    ],
    fill: 'rgba(100, 160, 255, 0.45)',
  },
  {
    selectors: [
      `${tagSelector('note')}[data-note-range-selected] ${rectVariantSelector('note-click-target')}`,
    ],
    fill: SELECTED_FILL,
  },
  {
    selectors: [
      `${tagSelector('lyric')}[data-lyric-range-selected] ${rectVariantSelector('lyric-click-target')}`,
    ],
    fill: SELECTED_FILL,
  },
  // A click-and-click gesture's anchor, while it's still waiting on a second
  // click (`usePreviewClickSelection`'s `pendingSecondClick` mirrored onto
  // the preview container as `data-pending-selection`), paints in this amber
  // "pending" color instead of the committed-selection blue above, so
  // mid-gesture never reads as an already-final selection. These win on
  // specificity (one extra ancestor attribute selector) whenever the
  // container carries the pending flag.
  {
    selectors: [
      `[data-pending-selection] ${tagSelector('note')}[data-note-range-selected] ${rectVariantSelector('note-click-target')}`,
    ],
    fill: 'rgba(217, 119, 6, 0.25)',
  },
  {
    selectors: [
      `[data-pending-selection] ${tagSelector('lyric')}[data-lyric-range-selected] ${rectVariantSelector('lyric-click-target')}`,
    ],
    fill: 'rgba(217, 119, 6, 0.25)',
  },
  {
    selectors: [
      `[${HOVERED}] > ${rectVariantSelector('part-label-click-target')}`,
      `${rectVariantSelector('part-label-click-target')}[${DATA_RANGE_ACTIVE_FLAG.partLabel}]`,
    ],
    fill: LABEL_ACTIVE_FILL,
  },
  {
    selectors: [
      `[${HOVERED}] > ${rectVariantSelector('lyric-label-click-target')}`,
      `${rectVariantSelector('lyric-label-click-target')}[${DATA_RANGE_ACTIVE_FLAG.lyricLabel}]`,
    ],
    fill: LABEL_ACTIVE_FILL,
  },
  // Not an interaction fill, but it needs the same typed selector: a harmonica
  // tab for a pitch the harmonica can't play. Rust writes the same red onto
  // the exported SVG/PDF (`UNPLAYABLE_FILL` in `src/serializer/text.rs`).
  {
    selectors: [
      `.preview-page svg text${variantSelector('unplayable-note-head')}`,
    ],
    fill: '#d32f2f',
  },
]

/** Builds the stylesheet text — split out from
 * `injectPreviewInteractionStyles` so it's testable without a DOM. */
export function buildPreviewInteractionCss(): string {
  return PREVIEW_INTERACTION_RULES.map(
    ({ selectors, fill }) => `${selectors.join(',\n')} {\n  fill: ${fill};\n}`,
  ).join('\n\n')
}

/** Call once, before the app renders. */
export function injectPreviewInteractionStyles(): void {
  const style = document.createElement('style')
  style.textContent = buildPreviewInteractionCss()
  document.head.appendChild(style)
}
