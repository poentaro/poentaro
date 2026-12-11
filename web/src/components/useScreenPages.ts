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

/** Where a key sends the page, given the page on show and the last page:
 * arrows and Page Up/Down (what Bluetooth page-turn pedals send) and Space
 * turn one page, Shift+Space one back, Home and End go to the first and last
 * page. `undefined` for any other key. */
function pageForKey(
  event: KeyboardEvent,
  page: number,
  lastPage: number,
): number | undefined {
  if (event.altKey || event.ctrlKey || event.metaKey) return undefined
  if (event.key === ' ') return event.shiftKey ? page - 1 : page + 1
  if (event.shiftKey) return undefined
  switch (event.key) {
    case 'ArrowRight':
    case 'ArrowDown':
    case 'PageDown':
      return page + 1
    case 'ArrowLeft':
    case 'ArrowUp':
    case 'PageUp':
      return page - 1
    case 'Home':
      return 0
    case 'End':
      return lastPage
    default:
      return undefined
  }
}

/** Where keys type, move a caret or work an open menu or dialog rather than
 * turn the page. */
function keysBelongElsewhere(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable ||
      target.closest(
        'input, textarea, select, .monaco-editor, [role="menu"], [role="dialog"], [role="listbox"]',
      ) !== null)
  )
}

/** A control Space would press: Space presses it, unless it is one of the
 * page-turn buttons, where Space turns the page once, not twice. */
function spacePressesControl(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    target.closest('button, a, [role="button"], summary') !== null &&
    target.closest('.page-turn-bar') === null
  )
}

/**
 * Screen view's page turning: one page of `pageCount` shows at a time, the
 * keys `pageForKey` knows turn it, and `showPageOf` turns to whatever a caret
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
    const isPageKey = (event: KeyboardEvent) =>
      !keysBelongElsewhere(event.target) &&
      !(event.key === ' ' && spacePressesControl(event.target))
    const handleKeyDown = (event: KeyboardEvent) => {
      if (!isPageKey(event)) return
      const target = pageForKey(event, visiblePageRef.current, lastPage)
      if (target === undefined) return
      event.preventDefault()
      goTo(target)
    }
    // A focused page-turn button would also take Space's key-up as a press.
    const handleKeyUp = (event: KeyboardEvent) => {
      if (event.key === ' ' && isPageKey(event)) event.preventDefault()
    }
    document.addEventListener('keydown', handleKeyDown)
    document.addEventListener('keyup', handleKeyUp)
    return () => {
      document.removeEventListener('keydown', handleKeyDown)
      document.removeEventListener('keyup', handleKeyUp)
    }
  }, [enabled, goTo, lastPage])

  return {
    visiblePage: enabled ? visiblePage : null,
    pageCount,
    turn,
    goTo,
    showPageOf,
  }
}
