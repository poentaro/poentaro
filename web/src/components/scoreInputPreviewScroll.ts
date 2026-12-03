import { rectVariantSelector, tagSelector } from '../dataAttributes'
import type { NoteCellIn } from '../poentaroWasm'

export function scoreInputNoteSelector({
  sourcePartIndex,
  noteId,
}: NoteCellIn) {
  return `${tagSelector('note', { sourcePartIndex, noteId })} ${rectVariantSelector('playback-cursor-rect')}`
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
