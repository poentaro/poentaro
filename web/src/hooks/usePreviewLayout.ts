import { useCallback, useMemo, useState } from 'react'
import type { ElementSize } from '../components/useElementSize'
import type { PageLayout, ScoreOrder } from '../poentaroWasm'

/** `pages`: the score on A4 pages, as it prints. `screen`: pages the size of
 * the preview, turned one at a time, so systems wrap to the screen. */
export type PreviewView = 'pages' | 'screen'

export interface PreviewLayout {
  view: PreviewView
  fullscreen: boolean
  setFullscreen: (fullscreen: boolean) => void
  setView: (view: PreviewView) => void
  scoreOrder: ScoreOrder
  setScoreOrder: (order: ScoreOrder) => void
  /** Reported by `Preview` whenever its pages area resizes. */
  setContainerSize: (size: ElementSize) => void
  /** What the preview renders on; exports always use A4. */
  pageLayout: PageLayout
}

const STORAGE_KEY = 'poentaro:preview-view'
/** What Screen view was stored as when it was called max view. */
const LEGACY_SCREEN_VALUE = 'max'

function storedView(): PreviewView {
  try {
    const stored = localStorage.getItem(STORAGE_KEY)
    return stored === 'screen' || stored === LEGACY_SCREEN_VALUE
      ? 'screen'
      : 'pages'
  } catch {
    return 'pages'
  }
}

const A4: PageLayout = { tag: 'a4' }
const NO_SIZE: ElementSize = { widthPx: 0, heightPx: 0 }

/** The preview's page view, remembered across visits, plus the page layout
 * to render it on. Only Screen view follows the preview's size, so resizing
 * re-renders nothing on A4 pages. */
export function usePreviewLayout(): PreviewLayout {
  const [preferredView, setViewState] = useState<PreviewView>(storedView)
  const [fullscreen, setFullscreen] = useState(false)
  const view = fullscreen ? 'screen' : preferredView
  const [scoreOrder, setScoreOrder] = useState<ScoreOrder>('expanded')
  const [containerSize, setContainerSizeState] = useState(NO_SIZE)
  const setView = useCallback((next: PreviewView) => {
    setViewState(next)
    try {
      localStorage.setItem(STORAGE_KEY, next)
    } catch {
      // A remembered view is a convenience; the choice still applies now.
    }
  }, [])
  const setContainerSize = useCallback(
    ({ widthPx, heightPx }: ElementSize) =>
      setContainerSizeState({
        widthPx: Math.floor(widthPx),
        heightPx: Math.floor(heightPx),
      }),
    [],
  )
  const { widthPx, heightPx } = view === 'screen' ? containerSize : NO_SIZE
  const pageLayout = useMemo<PageLayout>(
    () =>
      widthPx > 0 && heightPx > 0
        ? { tag: 'screen', val: { widthPx, heightPx } }
        : A4,
    [widthPx, heightPx],
  )
  return {
    view,
    fullscreen,
    setFullscreen,
    setView,
    scoreOrder,
    setScoreOrder,
    setContainerSize,
    pageLayout,
  }
}
