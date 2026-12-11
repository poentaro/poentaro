import { type RefObject, useEffect } from 'react'

/** An element's content box, padding excluded, in CSS pixels. */
export interface ElementSize {
  widthPx: number
  heightPx: number
}

/** How long a resize must settle before `onSizeChange` hears of it, so
 * dragging a pane divider doesn't re-render the score on every frame. */
const SETTLE_MS = 150

/** Reports `ref`'s content size on mount and whenever it settles on a new
 * size. */
export function useElementSize(
  ref: RefObject<HTMLElement | null>,
  onSizeChange: ((size: ElementSize) => void) | undefined,
): void {
  useEffect(() => {
    const element = ref.current
    if (!element || !onSizeChange) return
    let timer: number | undefined
    const observer = new ResizeObserver(([entry]) => {
      if (!entry) return
      const { width, height } = entry.contentRect
      window.clearTimeout(timer)
      timer = window.setTimeout(
        // Whole pixels, rounded down: a page a fraction of a pixel taller
        // than the preview would overflow it.
        () =>
          onSizeChange({
            widthPx: Math.floor(width),
            heightPx: Math.floor(height),
          }),
        SETTLE_MS,
      )
    })
    observer.observe(element)
    onSizeChange({
      widthPx: element.clientWidth,
      heightPx: element.clientHeight,
    })
    return () => {
      window.clearTimeout(timer)
      observer.disconnect()
    }
  }, [ref, onSizeChange])
}
