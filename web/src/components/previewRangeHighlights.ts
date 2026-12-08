import type { HitTargetRole } from '../poentaroWasm'
import {
  hitTargetsIn,
  type OverlayLayer,
  paintLayer,
} from './previewHitTargets'
import type { LyricCell, NoteCell } from './previewSelection'

/** Paints every `role` target whose note is in `cells` into `layer`,
 * flagged with `flag` for the fill CSS. Cheap and idempotent, so it is safe
 * to re-run on every relevant render, including after a page re-renders. */
function applyPersistedHighlights(
  container: HTMLElement,
  cells: (NoteCell | LyricCell)[],
  role: HitTargetRole,
  layer: OverlayLayer,
  flag: string,
): void {
  const key = (sourcePartIndex: number, noteId: number) =>
    `${sourcePartIndex}:${noteId}`
  const selected = new Set(
    cells.map(({ sourcePartIndex, noteId }) => key(sourcePartIndex, noteId)),
  )
  paintLayer(
    container,
    layer,
    hitTargetsIn(container, role)
      .filter(
        ({ target: { tag } }) =>
          (tag.tag === 'note' || tag.tag === 'lyric') &&
          selected.has(key(tag.val.sourcePartIndex, tag.val.noteId)),
      )
      .map((placed) => ({ placed, groupAttributes: { [flag]: '' } })),
  )
}

/** Shows the note-range selection. */
export function applyPersistedNoteHighlights(
  container: HTMLElement,
  cells: NoteCell[],
): void {
  applyPersistedHighlights(
    container,
    cells,
    'note-click-target',
    'note-range',
    'data-note-range-selected',
  )
}

/** Shows the lyric-range selection. */
export function applyPersistedLyricHighlights(
  container: HTMLElement,
  cells: LyricCell[],
): void {
  applyPersistedHighlights(
    container,
    cells,
    'lyric-click-target',
    'lyric-range',
    'data-lyric-range-selected',
  )
}
