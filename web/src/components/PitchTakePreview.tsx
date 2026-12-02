import { useEffect, useRef } from 'react'
import {
  rectVariantSelector,
  tagFromElement,
  tagSelector,
} from '../dataAttributes'
import type { NoteCellIn, PitchInputPreview } from '../poentaroWasm'
import type { PitchInputPlayback } from '../types'
import type { PitchStep } from '../utils/scorePitchInput'
import { renderSvgDocument } from './PreviewSvgRenderer'
import { PLAYBACK_CURSOR_FILL, usePlaybackCursor } from './usePlaybackCursor'

export function PitchTakePreview({
  preview,
  current,
  playback,
  onSelect,
}: {
  preview: PitchInputPreview
  current: PitchStep | undefined
  playback?: PitchInputPlayback
  onSelect?: (note: NoteCellIn) => void
}) {
  const containerRef = useRef<HTMLElement>(null)

  usePlaybackCursor(containerRef, playback?.audio, playback?.timings, false)

  useEffect(() => {
    const container = containerRef.current
    if (!container || !current || playback) return
    const notes = preview.spans.filter(
      ({ start, end }) =>
        start !== undefined &&
        end !== undefined &&
        current.ranges.some(
          ({ startByte, endByte }) => start < endByte && end > startByte,
        ),
    )
    const selectors = new Set(
      notes.map(
        ({ sourcePartIndex, noteId }) =>
          `${tagSelector('note', { sourcePartIndex, noteId })} ${rectVariantSelector('playback-cursor-rect')}`,
      ),
    )
    if (selectors.size === 0) return
    const targets = container.querySelectorAll<SVGRectElement>(
      [...selectors].join(','),
    )
    for (const target of targets) {
      target.setAttribute('fill', PLAYBACK_CURSOR_FILL)
    }
    const target = targets[0]
    if (target) {
      const note = target.getBoundingClientRect()
      const viewport = container.getBoundingClientRect()
      if (note.top < viewport.top || note.bottom > viewport.bottom) {
        target.scrollIntoView({ block: 'nearest' })
      }
    }
    return () => {
      for (const target of targets) target.setAttribute('fill', 'transparent')
    }
  }, [preview, current, playback])

  useEffect(() => {
    const container = containerRef.current
    if (!container || !onSelect) return

    const select = ({ target }: MouseEvent) => {
      const group =
        target instanceof Element ? target.closest(tagSelector('note')) : null
      const note = group ? tagFromElement(group) : undefined
      if (note?.tag === 'note') onSelect(note.val)
    }
    container.addEventListener('click', select)
    return () => container.removeEventListener('click', select)
  }, [onSelect])

  return (
    <figure
      ref={containerRef}
      className="score-input-preview"
      aria-label="Pitch preview"
    >
      {preview.documents.map(renderSvgDocument)}
    </figure>
  )
}
