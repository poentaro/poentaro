import { useCallback, useMemo, useState } from 'react'
import type { ElementSize } from '../components/useElementSize'
import type { PageLayout, ScoreOrder } from '../poentaroWasm'

export type PreviewView = 'pages' | 'screen' | 'screen-scroll'

const DEFAULT_VIEW: PreviewView = 'screen-scroll'

export interface PreviewLayout {
  view: PreviewView
  fullscreen: boolean
  setFullscreen: (fullscreen: boolean) => void
  setView: (view: PreviewView) => void
  zoom: number
  canZoomIn: boolean
  canZoomOut: boolean
  zoomIn: () => void
  zoomOut: () => void
  scoreOrder: ScoreOrder
  setScoreOrder: (order: ScoreOrder) => void
  /** Reported by `Preview` whenever its pages area resizes. */
  setContainerSize: (size: ElementSize) => void
  /** What the preview renders on; exports always use A4. */
  pageLayout: PageLayout
}

export const PREVIEW_VIEW_STORAGE_KEY = 'poentaro:preview-view:v2'

/** Where the view was remembered while A4 pages were the default. A choice
 * stored there was mostly that old default, so it is dropped rather than
 * read, and everyone opens in Screen view once. */
export const LEGACY_PREVIEW_VIEW_STORAGE_KEY = 'poentaro:preview-view'

function storedView(): PreviewView {
  try {
    localStorage.removeItem(LEGACY_PREVIEW_VIEW_STORAGE_KEY)
    const view = localStorage.getItem(PREVIEW_VIEW_STORAGE_KEY)
    if (view === 'pages' || view === 'screen' || view === 'screen-scroll') {
      return view
    }
  } catch {
    // Storage can be unavailable.
  }
  return DEFAULT_VIEW
}

const ZOOM_STEP = 0.25
const MIN_ZOOM = 0.75
const MAX_ZOOM = 2

const A4: PageLayout = { tag: 'a4' }
const NO_SIZE: ElementSize = { widthPx: 0, heightPx: 0 }

/** The preview's page view, remembered across visits, plus the page layout
 * to render it on. Only Screen view follows the preview's size, so resizing
 * re-renders nothing on A4 pages. */
export function usePreviewLayout(): PreviewLayout {
  const [preferredView, setViewState] = useState<PreviewView>(storedView)
  const [fullscreen, setFullscreen] = useState(false)
  const [zoom, setZoom] = useState(1)
  const view =
    fullscreen && preferredView === 'pages' ? DEFAULT_VIEW : preferredView
  const [scoreOrder, setScoreOrder] = useState<ScoreOrder>('expanded')
  const [containerSize, setContainerSizeState] = useState(NO_SIZE)
  const setView = useCallback((next: PreviewView) => {
    setViewState(next)
    try {
      localStorage.setItem(PREVIEW_VIEW_STORAGE_KEY, next)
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
  // Reflow Screen pages at the requested scale so systems wrap to the pane.
  const widthPx =
    view !== 'pages' ? Math.floor(containerSize.widthPx / zoom) : 0
  const heightPx =
    view !== 'pages' ? Math.floor(containerSize.heightPx / zoom) : 0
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
    zoom,
    canZoomIn: zoom < MAX_ZOOM,
    canZoomOut: zoom > MIN_ZOOM,
    zoomIn: () => setZoom((scale) => Math.min(scale + ZOOM_STEP, MAX_ZOOM)),
    zoomOut: () => setZoom((scale) => Math.max(scale - ZOOM_STEP, MIN_ZOOM)),
    scoreOrder,
    setScoreOrder,
    setContainerSize,
    pageLayout,
  }
}
