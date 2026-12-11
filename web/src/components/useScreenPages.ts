import { type RefObject, useCallback, useEffect, useRef, useState } from 'react'

export interface ScreenPages {
  /** The page on show, or `null` outside Screen view, where every page
   * shows and the preview scrolls. */
  visiblePage: number | null
  pageCount: number
  /** Turns `delta` pages forward (or back, when negative). */
  turn: (delta: number) => void
  /** Turns straight to `page` (0-based). */
  goTo: (page: number) => void
  /** Turns to the page holding `element`, so a reveal of it can land. */
  showPageOf: (element: Element) => void
}

/** Keys that turn a page. Bluetooth page-turn pedals send these too. */
const PAGE_KEYS: Record<string, number> = {
  ArrowRight: 1,
  ArrowDown: 1,
  PageDown: 1,
  ArrowLeft: -1,
  ArrowUp: -1,
  PageUp: -1,
}

/** Where keys type or move a caret rather than turn the page. */
function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable ||
      target.closest('input, textarea, select, .monaco-editor') !== null)
  )
}

/**
 * Screen view's page turning: one page of `pageCount` shows at a time, the
 * keys in `PAGE_KEYS` turn it, and `showPageOf` turns to whatever a caret
 * move, selection or playback needs to reveal. Off (`enabled` false), every
 * page shows.
 */
export function useScreenPages(
  containerRef: RefObject<HTMLElement | null>,
  pageCount: number,
  enabled: boolean,
): ScreenPages {
  const [page, setPage] = useState(0)
  const lastPage = Math.max(0, pageCount - 1)
  const visiblePage = Math.min(page, lastPage)
  const visiblePageRef = useRef(visiblePage)
  visiblePageRef.current = visiblePage

  const goTo = useCallback(
    (target: number) => setPage(Math.min(Math.max(target, 0), lastPage)),
    [lastPage],
  )
  const turn = useCallback(
    (delta: number) => goTo(visiblePageRef.current + delta),
    [goTo],
  )

  const showPageOf = useCallback(
    (element: Element) => {
      const container = containerRef.current
      const holder = element.closest('.preview-page')
      if (!enabled || !container || !holder) return
      const index = [...container.querySelectorAll('.preview-page')].indexOf(
        holder,
      )
      if (index >= 0 && index !== visiblePageRef.current) setPage(index)
    },
    [containerRef, enabled],
  )

  useEffect(() => {
    if (!enabled) return
    const handleKeyDown = (event: KeyboardEvent) => {
      const delta = PAGE_KEYS[event.key]
      if (
        delta === undefined ||
        event.altKey ||
        event.ctrlKey ||
        event.metaKey ||
        event.shiftKey ||
        isTyping(event.target)
      ) {
        return
      }
      event.preventDefault()
      turn(delta)
    }
    document.addEventListener('keydown', handleKeyDown)
    return () => document.removeEventListener('keydown', handleKeyDown)
  }, [enabled, turn])

  return {
    visiblePage: enabled ? visiblePage : null,
    pageCount,
    turn,
    goTo,
    showPageOf,
  }
}
