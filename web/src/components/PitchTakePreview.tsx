import { useLayoutEffect, useRef } from 'react'
import { rectVariantSelector, tagSelector } from '../dataAttributes'
import type { PitchInputPreview } from '../poentaroWasm'
import type { PitchStep } from '../utils/scorePitchInput'
import { renderSvgDocument } from './PreviewSvgRenderer'
import { PLAYBACK_CURSOR_FILL } from './usePlaybackCursor'

export function PitchTakePreview({
  preview,
  current,
}: {
  preview: PitchInputPreview
  current: PitchStep | undefined
}) {
  const containerRef = useRef<HTMLElement>(null)

  useLayoutEffect(() => {
    const container = containerRef.current
    if (!container || !current) return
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
  }, [preview, current])

  return (
    <figure
      ref={containerRef}
      className="score-input-preview score-input-preview--pitch"
      aria-label="Pitch preview"
    >
      {preview.documents.map(renderSvgDocument)}
    </figure>
  )
}
