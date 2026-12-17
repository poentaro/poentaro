import { useEffect } from 'react'
import type { NoteTiming, Tag } from '../poentaroWasm'
import {
  type ActiveNote,
  groupNoteTimingsByPart,
  resolveActiveMeasure,
  resolveActiveNotes,
} from './playbackCursorPosition'
import { cursorsInMeasure, revealPlaybackCursors } from './playbackCursorReveal'
import { hitTargetsIn, paintLayer, tagMatches } from './previewHitTargets'

export const PLAYBACK_CURSOR_FILL = 'rgba(220,38,38,0.25)'

function noteKey(note: ActiveNote): string {
  return note.sequenceEntryIndex === undefined
    ? `${note.sourcePartIndex}:${note.noteId}`
    : `${note.sourcePartIndex}:${note.noteId}:${note.sequenceEntryIndex}`
}

/** Paints the sounding notes' cursor rects, and their syllables', and
 * returns the notes' rects. */
function paintActiveNotes(
  container: HTMLElement,
  active: ActiveNote[],
): SVGRectElement[] {
  const fill = { rectAttributes: { fill: PLAYBACK_CURSOR_FILL } }
  const sounding = (kind: 'note' | 'playback-lyric') => (tag: Tag) =>
    active.some((note) =>
      tagMatches(tag, kind, {
        sourcePartIndex: note.sourcePartIndex,
        noteId: note.noteId,
        sequenceEntryIndex: note.sequenceEntryIndex,
      }),
    )
  const notes = paintLayer(
    container,
    'playback-note',
    hitTargetsIn(container, 'playback-cursor-rect')
      .filter(({ target }) => sounding('note')(target.tag))
      .map((placed) => ({ placed, ...fill })),
  )
  paintLayer(
    container,
    'playback-lyric',
    hitTargetsIn(container, 'playback-lyric-rect')
      .filter(({ target }) => sounding('playback-lyric')(target.tag))
      .map((placed) => ({ placed, ...fill })),
  )
  return notes
}

/**
 * Highlights the sounding note/rest and any linked syllable backgrounds in sync with
 * audio playback, independently per part. Runs outside
 * React state/rendering (rAF, direct attribute writes) since it updates
 * every animation frame.
 */
export function usePlaybackCursor(
  containerRef: React.RefObject<HTMLElement | null>,
  audio: HTMLAudioElement | null | undefined,
  noteTimings: NoteTiming[] | undefined,
  expanded: boolean,
  revealNote?: (container: HTMLElement, target: SVGRectElement) => void,
  /** Screen view: turns to the page holding the sounding note. */
  showPageOf?: (element: Element) => void,
) {
  useEffect(() => {
    const container = containerRef.current
    if (!audio || !container || !noteTimings || noteTimings.length === 0) {
      return
    }

    const matchSequenceEntry =
      expanded &&
      noteTimings.some((timing) => timing.sequenceEntryIndex !== undefined)
    const timingsByPart = groupNoteTimingsByPart(noteTimings)
    let activeKey = ''
    let painted: SVGRectElement[] = []
    let rafId: number | null = null

    const reveal = (rects: SVGRectElement[]) => {
      const measure = resolveActiveMeasure(audio.currentTime, noteTimings)
      const playing = cursorsInMeasure(
        container,
        rects,
        measure && {
          ...measure,
          sequenceEntryIndex: matchSequenceEntry
            ? measure.sequenceEntryIndex
            : undefined,
        },
      )
      const [first] = playing
      if (!first) return
      showPageOf?.(first)
      if (revealNote) revealNote(container, first)
      else revealPlaybackCursors(container, playing)
    }

    const clearActive = () => {
      paintActiveNotes(container, [])
      activeKey = ''
      painted = []
    }

    const updatePosition = () => {
      const active = resolveActiveNotes(audio.currentTime, timingsByPart).map(
        (note) =>
          matchSequenceEntry
            ? note
            : { ...note, sequenceEntryIndex: undefined },
      )
      const key = active.map(noteKey).join(',')
      // Repaints when a re-render replaced the page under the cursor too.
      if (key === activeKey && painted.every((rect) => rect.isConnected)) return
      const changed = key !== activeKey
      activeKey = key
      painted = paintActiveNotes(container, active)
      if (changed) reveal(painted)
    }

    const tick = () => {
      updatePosition()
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
      clearActive()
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
  }, [containerRef, audio, noteTimings, expanded, revealNote, showPageOf])
}
