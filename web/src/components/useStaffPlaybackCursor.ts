import { useEffect } from 'react'
import type { NoteTiming, StaffMeasure } from '../poentaroWasm'
import { resolveActiveMeasure } from './playbackCursorPosition'
import {
  applyStaffPlaybackCursor,
  STAFF_PLAYBACK_CURSOR_TEST_ID,
} from './previewStaffMeasures'

function scrollIntoViewIfNeeded(container: HTMLElement, element: Element) {
  const bounds = element.getBoundingClientRect()
  const view = container.getBoundingClientRect()
  if (bounds.top < view.top || bounds.bottom > view.bottom) {
    element.scrollIntoView({ block: 'center', inline: 'nearest' })
  }
}

/**
 * The staff view's playback cursor: highlights the measure playing in
 * `audio`, scrolling it into view as playback reaches it. Runs on
 * animation frames, outside React, like `usePlaybackCursor`.
 */
export function useStaffPlaybackCursor(
  containerRef: React.RefObject<HTMLDivElement | null>,
  audio: HTMLAudioElement | null | undefined,
  noteTimings: NoteTiming[] | undefined,
  staffMeasures: StaffMeasure[] | undefined,
  expanded: boolean,
  /** Screen view: turns to the page holding the playing measure. */
  showPageOf?: (element: Element) => void,
) {
  useEffect(() => {
    const container = containerRef.current
    if (
      !audio ||
      !container ||
      !staffMeasures ||
      !noteTimings ||
      noteTimings.length === 0
    ) {
      return
    }

    let paintedKey: string | null = null
    let rafId: number | null = null

    const paint = () => {
      const active = resolveActiveMeasure(audio.currentTime, noteTimings)
      const key = active
        ? `${active.measureIndex}:${active.sequenceEntryIndex ?? ''}`
        : null
      const stillPainted =
        key === null ||
        container.querySelector(
          `[data-testid="${STAFF_PLAYBACK_CURSOR_TEST_ID}"]`,
        ) !== null
      // Repaint when the measure changes, or when the pages were swapped
      // in afresh and took the old rect with them.
      if (key === paintedKey && stillPainted) return
      const element = applyStaffPlaybackCursor(
        container,
        staffMeasures,
        active,
        expanded,
      )
      if (element && key !== paintedKey) {
        showPageOf?.(element)
        scrollIntoViewIfNeeded(container, element)
      }
      paintedKey = key
    }

    const tick = () => {
      paint()
      rafId = requestAnimationFrame(tick)
    }
    const start = () => {
      if (rafId === null) rafId = requestAnimationFrame(tick)
    }
    const stop = () => {
      if (rafId !== null) {
        cancelAnimationFrame(rafId)
        rafId = null
      }
      applyStaffPlaybackCursor(container, staffMeasures, undefined, expanded)
      paintedKey = null
    }

    audio.addEventListener('play', start)
    audio.addEventListener('pause', stop)
    audio.addEventListener('ended', stop)
    if (!audio.paused) start()

    return () => {
      audio.removeEventListener('play', start)
      audio.removeEventListener('pause', stop)
      audio.removeEventListener('ended', stop)
      stop()
    }
  }, [containerRef, audio, noteTimings, staffMeasures, expanded, showPageOf])
}
