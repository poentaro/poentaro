import { useEffect, useLayoutEffect, useRef } from 'react'
import { tagFromElement, tagSelector } from '../dataAttributes'
import type { NoteCellIn, PitchInputPreview, PitchStep } from '../poentaroWasm'
import type { PitchInputPlayback } from '../types'
import { renderSvgDocument } from './PreviewSvgRenderer'
import {
  revealScoreInputNote,
  scoreInputNoteSelector,
} from './scoreInputPreviewScroll'
import { PLAYBACK_CURSOR_FILL, usePlaybackCursor } from './usePlaybackCursor'

export function PitchTakePreview({
  preview,
  current,
  completedTarget,
  playback,
  onSelect,
  label = 'Pitch preview',
}: {
  preview: PitchInputPreview
  current: PitchStep | undefined
  completedTarget?: PitchStep
  playback?: PitchInputPlayback
  onSelect?: (note: NoteCellIn) => void
  label?: string
}) {
  const containerRef = useRef<HTMLElement>(null)

  usePlaybackCursor(containerRef, playback?.audio, playback?.timings, false)

  useLayoutEffect(() => {
    const container = containerRef.current
    const step = current ?? completedTarget
    if (!container || !step || playback) return
    const notes = preview.spans.filter(
      ({ start, end }) =>
        start !== undefined &&
        end !== undefined &&
        step.ranges.some(
          ({ startByte, endByte }) => start < endByte && end > startByte,
        ),
    )
    const selectors = new Set(notes.map(scoreInputNoteSelector))
    if (selectors.size === 0) return
    const targets = container.querySelectorAll<SVGRectElement>(
      [...selectors].join(','),
    )
    const target = targets[0]
    if (target) revealScoreInputNote(container, target)
    if (!current) return

    for (const target of targets) {
      target.setAttribute('fill', PLAYBACK_CURSOR_FILL)
    }
    return () => {
      for (const target of targets) target.setAttribute('fill', 'transparent')
    }
  }, [preview, current, completedTarget, playback])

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
      aria-label={label}
    >
      {preview.documents.map(renderSvgDocument)}
    </figure>
  )
}
