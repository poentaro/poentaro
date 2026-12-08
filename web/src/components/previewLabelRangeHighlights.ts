import { DATA_RANGE_ACTIVE_FLAG } from '../dataAttributes'
import { type ClickableElementId, poentaroWasm } from '../poentaroWasm'
import type { LyricSpan, NoteSpan } from '../types'
import { clickableElementIdFromTag } from './clickableElementId'
import { hitTargetsIn, paintLayer } from './previewHitTargets'
import type { LyricCell, NoteCell } from './previewSelection'

/** Marks every `kind` label click-target rect whose notes (part label) or
 * syllables (lyric label) are all selected with `flag`, clearing it from the
 * rest. Wasm decides which labels count (`fully_selected_labels`). */
function applyLabelHighlights(
  container: HTMLElement,
  kind: 'part-label' | 'lyric-label',
  flag: string,
  selected: {
    noteSpans: NoteSpan[]
    lyricSpans: LyricSpan[]
    noteCells: NoteCell[]
    lyricCells: LyricCell[]
  },
): void {
  const labels = hitTargetsIn(container, `${kind}-click-target`).flatMap(
    (placed) => {
      const id = clickableElementIdFromTag(placed.target.tag)
      return id ? [{ placed, id }] : []
    },
  )
  if (labels.length === 0) return
  const fullySelected = poentaroWasm().fullySelectedLabels(
    selected.noteSpans,
    selected.lyricSpans,
    labels.map(({ id }): ClickableElementId => id),
    selected.noteCells,
    selected.lyricCells,
  )
  paintLayer(
    container,
    `${kind}-range`,
    labels
      .filter((_, index) => fullySelected[index])
      .map(({ placed }) => ({ placed, rectAttributes: { [flag]: '' } })),
  )
}

/** Re-applies the lyric-label fill from the given selected lyric cells: a
 * lyric label reads as selected once every syllable it covers (its lyric
 * part across its whole system) is selected. The lyric-side mirror of
 * `applyPersistedPartLabelHighlights`. */
export function applyPersistedLyricLabelHighlights(
  container: HTMLElement,
  lyricSpans: LyricSpan[],
  selectedLyricCells: LyricCell[],
): void {
  applyLabelHighlights(
    container,
    'lyric-label',
    DATA_RANGE_ACTIVE_FLAG.lyricLabel,
    {
      noteSpans: [],
      lyricSpans,
      noteCells: [],
      lyricCells: selectedLyricCells,
    },
  )
}

/** Re-applies the part-label fill from the given selected note cells: a
 * part label reads as selected once every note/rest it covers (its part
 * across its whole system) is selected, so the fill persists after the
 * second click (and survives an SVG DOM swap, same as
 * `applyPersistedNoteHighlights`) and also reflects a selection made some
 * other way (e.g. typing in the editor). */
export function applyPersistedPartLabelHighlights(
  container: HTMLElement,
  noteSpans: NoteSpan[],
  selectedNoteCells: NoteCell[],
): void {
  applyLabelHighlights(
    container,
    'part-label',
    DATA_RANGE_ACTIVE_FLAG.partLabel,
    {
      noteSpans,
      lyricSpans: [],
      noteCells: selectedNoteCells,
      lyricCells: [],
    },
  )
}
