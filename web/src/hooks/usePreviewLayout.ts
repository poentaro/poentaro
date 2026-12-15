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

const ZOOM_STEP = 0.25
const MIN_ZOOM = 0.75
const MAX_ZOOM = 2

const A4: PageLayout = { tag: 'a4' }
const NO_SIZE: ElementSize = { widthPx: 0, heightPx: 0 }

/** The preview's page view and the layout to render it on. Screen layouts
 * follow the preview size, while A4 stays fixed. */
export function usePreviewLayout(): PreviewLayout {
  const [preferredView, setView] = useState<PreviewView>(DEFAULT_VIEW)
  const [fullscreen, setFullscreen] = useState(false)
  const [zoom, setZoom] = useState(1)
  const view =
    fullscreen && preferredView === 'pages' ? DEFAULT_VIEW : preferredView
  const [scoreOrder, setScoreOrder] = useState<ScoreOrder>('expanded')
  const [containerSize, setContainerSizeState] = useState(NO_SIZE)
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
    view === 'screen' ? Math.floor(containerSize.heightPx / zoom) : 0
  const pageLayout = useMemo<PageLayout>(() => {
    if (widthPx <= 0) return A4
    if (view === 'screen-scroll') {
      return { tag: 'continuous', val: { widthPx } }
    }
    if (heightPx <= 0) return A4
    return { tag: 'screen', val: { widthPx, heightPx } }
  }, [view, widthPx, heightPx])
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
