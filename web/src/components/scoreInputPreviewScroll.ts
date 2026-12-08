import type { NoteCellIn } from '../poentaroWasm'
import {
  hitTargetsIn,
  type PlacedHitTarget,
  tagMatches,
} from './previewHitTargets'

/** The cursor-rect targets of the given notes, in page order. */
export function scoreInputNoteTargets(
  container: HTMLElement,
  notes: NoteCellIn[],
): PlacedHitTarget[] {
  return hitTargetsIn(container, 'playback-cursor-rect').filter(({ target }) =>
    notes.some(({ sourcePartIndex, noteId }) =>
      tagMatches(target.tag, 'note', { sourcePartIndex, noteId }),
    ),
  )
}

export function revealScoreInputNote(
  container: HTMLElement,
  target: SVGRectElement,
) {
  const note = target.getBoundingClientRect()
  const top = container.getBoundingClientRect().top + container.clientTop
  const bottom = top + container.clientHeight

  if (note.top < top || note.height > container.clientHeight) {
    container.scrollTop += note.top - top
  } else if (note.bottom > bottom) {
    container.scrollTop += note.bottom - bottom
  }
}
