import { useEffect, useLayoutEffect, useRef } from 'react'
import type { NoteCellIn, PitchInputPreview, PitchStep } from '../poentaroWasm'
import type { PitchInputPlayback } from '../types'
import { renderSvgDocument } from './PreviewSvgRenderer'
import { paintLayer, topHitTargetAtPoint } from './previewHitTargets'
import {
  revealScoreInputNote,
  scoreInputNoteTargets,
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
    const targets = scoreInputNoteTargets(container, notes)
    if (targets.length === 0) return
    const [first] = paintLayer(
      container,
      current ? 'score-input' : 'reveal',
      targets.map((placed) => ({
        placed,
        rectAttributes: current ? { fill: PLAYBACK_CURSOR_FILL } : undefined,
      })),
    )
    if (first) revealScoreInputNote(container, first)
    if (!current) return
    return () => {
      paintLayer(container, 'score-input', [])
    }
  }, [preview, current, completedTarget, playback])

  useEffect(() => {
    const container = containerRef.current
    if (!container || !onSelect) return

    const select = ({ clientX, clientY }: MouseEvent) => {
      const note = topHitTargetAtPoint(clientX, clientY)?.target.tag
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
