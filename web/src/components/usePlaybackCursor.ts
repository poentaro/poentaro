import { useEffect } from 'react'
import {
  rectVariantSelector,
  tagFieldAttribute,
  tagSelector,
} from '../dataAttributes'
import type { NoteTiming } from '../poentaroWasm'
import {
  type ActiveNote,
  groupNoteTimingsByPart,
  resolveActiveNotes,
} from './playbackCursorPosition'

export const PLAYBACK_CURSOR_FILL = 'rgba(220,38,38,0.25)'
export const PLAYBACK_LYRIC_FILL = '#991b1b'

const noteHighlight = {
  tag: 'note',
  target: ` ${rectVariantSelector('playback-cursor-rect')}`,
  activeFill: PLAYBACK_CURSOR_FILL,
  idleFill: 'transparent',
} as const

const lyricHighlight = {
  tag: 'playback-lyric',
  target: '',
  activeFill: PLAYBACK_LYRIC_FILL,
  idleFill: 'inherit',
} as const

function noteKey(
  sourcePartIndex: number | string,
  noteId: number | string,
  sequenceEntryIndex?: number | string,
): string {
  return sequenceEntryIndex === undefined
    ? `${sourcePartIndex}:${noteId}`
    : `${sourcePartIndex}:${noteId}:${sequenceEntryIndex}`
}

function cursorSelector(note: ActiveNote): string {
  return `${tagSelector(noteHighlight.tag, note)}${noteHighlight.target}`
}

// Minimal DOM surface `clearStaleHighlights` needs — kept narrow (rather
// than typed against `Element`/`SVGRectElement` directly) so it's testable
// with plain duck-typed objects, no jsdom required.
interface CursorGroupLike {
  getAttribute(name: string): string | null
}
interface HighlightElementLike {
  closest(selector: string): CursorGroupLike | null
  setAttribute(name: string, value: string): void
}
interface CursorContainerLike {
  querySelectorAll(selector: string): Iterable<HighlightElementLike>
}

/** Clears highlighted elements whose current DOM keys are no longer active.
 * React can reuse an SVG element for another note after an edit while keeping
 * the fill written by playback, so use the key on the element itself.
 */
export function clearStaleHighlights(
  container: CursorContainerLike,
  keep: Set<string>,
  matchSequenceEntry = false,
  highlight: typeof noteHighlight | typeof lyricHighlight = noteHighlight,
): void {
  const { tag, target, activeFill, idleFill } = highlight
  const groupSelector = tagSelector(tag)
  const highlighted = container.querySelectorAll(
    `${groupSelector}${target}[fill="${activeFill}"]`,
  )
  for (const element of highlighted) {
    const group = element.closest(groupSelector)
    const partIndex = group?.getAttribute(
      tagFieldAttribute(tag, 'sourcePartIndex'),
    )
    const noteId = group?.getAttribute(tagFieldAttribute(tag, 'noteId'))
    const sequenceEntryIndex = matchSequenceEntry
      ? (group?.getAttribute(tagFieldAttribute(tag, 'sequenceEntryIndex')) ??
        undefined)
      : undefined
    const key =
      partIndex && noteId
        ? noteKey(partIndex, noteId, sequenceEntryIndex)
        : null
    if (!key || !keep.has(key)) {
      element.setAttribute('fill', idleFill)
    }
  }
}

/**
 * Highlights the sounding note/rest and any linked lyric glyphs in sync with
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
    let activeKeys = new Set<string>()
    let rafId: number | null = null

    const setHighlight = (note: ActiveNote) => {
      const rects = container.querySelectorAll<SVGRectElement>(
        cursorSelector(note),
      )
      for (const rect of rects) {
        rect.setAttribute('fill', PLAYBACK_CURSOR_FILL)
      }
      for (const lyric of container.querySelectorAll(
        tagSelector(lyricHighlight.tag, note),
      )) {
        lyric.setAttribute('fill', PLAYBACK_LYRIC_FILL)
      }
    }

    const scrollIntoViewIfNeeded = (note: ActiveNote) => {
      const rect = container.querySelector<SVGRectElement>(cursorSelector(note))
      if (!rect) return
      if (revealNote) {
        revealNote(container, rect)
        return
      }
      const noteBounds = rect.getBoundingClientRect()
      const viewBounds = container.getBoundingClientRect()
      const isVisible =
        noteBounds.top >= viewBounds.top &&
        noteBounds.bottom <= viewBounds.bottom
      if (!isVisible) {
        rect.scrollIntoView({ block: 'center', inline: 'nearest' })
      }
    }

    const clearHighlights = (keep: Set<string>) => {
      clearStaleHighlights(container, keep, matchSequenceEntry)
      clearStaleHighlights(container, keep, matchSequenceEntry, lyricHighlight)
    }

    const clearActive = () => {
      clearHighlights(new Set())
      activeKeys = new Set()
    }

    const updatePosition = () => {
      const active = resolveActiveNotes(audio.currentTime, timingsByPart).map(
        (note) =>
          matchSequenceEntry
            ? note
            : { ...note, sequenceEntryIndex: undefined },
      )
      const nextKeys = new Set(
        active.map((a) =>
          noteKey(a.sourcePartIndex, a.noteId, a.sequenceEntryIndex),
        ),
      )
      clearHighlights(nextKeys)
      let newlyActive: ActiveNote | null = null
      for (const a of active) {
        const key = noteKey(a.sourcePartIndex, a.noteId, a.sequenceEntryIndex)
        if (!activeKeys.has(key)) {
          setHighlight(a)
          newlyActive ??= a
        }
      }
      activeKeys = nextKeys
      if (newlyActive) {
        scrollIntoViewIfNeeded(newlyActive)
      }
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
  }, [containerRef, audio, noteTimings, expanded, revealNote])
}
