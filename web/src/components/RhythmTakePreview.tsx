import { useLayoutEffect, useRef } from 'react'
import type { NoteCellIn, NoteTiming, SvgDocument } from '../poentaroWasm'
import { renderSvgDocument } from './PreviewSvgRenderer'
import { paintLayer } from './previewHitTargets'
import {
  revealScoreInputNote,
  scoreInputNoteTargets,
} from './scoreInputPreviewScroll'
import { usePlaybackCursor } from './usePlaybackCursor'

export function RhythmTakePreview({
  documents,
  latestOnset,
  audio,
  timings,
}: {
  documents: SvgDocument[]
  latestOnset?: NoteCellIn
  audio?: HTMLAudioElement | null
  timings?: NoteTiming[]
}) {
  const containerRef = useRef<HTMLElement>(null)
  usePlaybackCursor(containerRef, audio, timings, false, revealScoreInputNote)

  // biome-ignore lint/correctness/useExhaustiveDependencies: Follow the latest onset after each render replaces the score SVG.
  useLayoutEffect(() => {
    const container = containerRef.current
    if (!container || !latestOnset) return
    const [target] = paintLayer(
      container,
      'reveal',
      scoreInputNoteTargets(container, [latestOnset])
        .slice(0, 1)
        .map((placed) => ({ placed })),
    )
    if (target) revealScoreInputNote(container, target)
  }, [documents, latestOnset])

  if (documents.length === 0) return null
  return (
    <figure
      ref={containerRef}
      className="score-input-preview"
      aria-label="Captured rhythm"
    >
      {documents.map(renderSvgDocument)}
    </figure>
  )
}
