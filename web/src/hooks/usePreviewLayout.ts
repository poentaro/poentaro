import { useCallback, useMemo, useRef, useState } from 'react'
import type { PageLayout, ScoreOrder } from '../poentaroWasm'
import {
  type PagesWidthMeasurement,
  type PaneState,
  pagesWidthIn,
} from './previewPagesWidth'

/** `pages`: the score on A4 pages, as it prints. `max`: one continuous page
 * as wide as the preview, so systems wrap to the screen. */
export type PreviewView = 'pages' | 'max'

export interface PreviewLayout {
  view: PreviewView
  fullscreen: boolean
  setFullscreen: (fullscreen: boolean) => void
  setView: (view: PreviewView) => void
  scoreOrder: ScoreOrder
  setScoreOrder: (order: ScoreOrder) => void
  /** Reported by `Preview` whenever its pages area resizes. */
  setContainerWidth: (widthPx: number) => void
  /** Reported the moment the editor is toggled, before its slide ends. */
  setEditorHidden: (hidden: boolean) => void
  /** The editor pane's settled width, while it shows beside the preview. */
  setEditorPaneWidth: (widthPx: number) => void
  /** What the preview renders on; exports always use A4. */
  pageLayout: PageLayout
  /** Max view's page with the editor toggled the other way, rendered ahead
   * so the toggle shows it at once. `null` when it isn't max view or the
   * width can't be told. */
  prefetchPageLayout: PageLayout | null
}

const STORAGE_KEY = 'poentaro:preview-view'

function storedView(): PreviewView {
  try {
    return localStorage.getItem(STORAGE_KEY) === 'max' ? 'max' : 'pages'
  } catch {
    return 'pages'
  }
}

const A4: PageLayout = { tag: 'a4' }

function continuous(widthPx: number | null): PageLayout | null {
  return widthPx && widthPx > 0 ? { tag: 'continuous', val: { widthPx } } : null
}

/** The preview's page view, remembered across visits, plus the page layout
 * to render it on. Only max view follows the preview's width, so resizing
 * re-renders nothing on A4 pages. */
export function usePreviewLayout(): PreviewLayout {
  const [preferredView, setViewState] = useState<PreviewView>(storedView)
  const [fullscreen, setFullscreen] = useState(false)
  const view = fullscreen ? 'max' : preferredView
  const [scoreOrder, setScoreOrder] = useState<ScoreOrder>('expanded')
  const [measured, setMeasured] = useState<PagesWidthMeasurement | null>(null)
  const [editorHidden, setEditorHidden] = useState(false)
  const [editorPaneWidth, setEditorPaneWidthState] = useState(0)
  const panesRef = useRef({ editorHidden, fullscreen })
  panesRef.current = { editorHidden, fullscreen }
  const setView = useCallback((next: PreviewView) => {
    setViewState(next)
    try {
      localStorage.setItem(STORAGE_KEY, next)
    } catch {
      // A remembered view is a convenience; the choice still applies now.
    }
  }, [])
  const setContainerWidth = useCallback(
    (widthPx: number) =>
      setMeasured({ widthPx: Math.floor(widthPx), ...panesRef.current }),
    [],
  )
  // A collapsed editor reports 0; its last width is what showing restores.
  const setEditorPaneWidth = useCallback((widthPx: number) => {
    if (widthPx > 0) setEditorPaneWidthState(widthPx)
  }, [])
  const widthIn = (panes: PaneState) =>
    measured && view === 'max'
      ? pagesWidthIn(measured, panes, editorPaneWidth)
      : null
  const maxWidth =
    widthIn({ editorHidden, fullscreen }) ??
    (view === 'max' ? (measured?.widthPx ?? 0) : 0)
  const prefetchWidth = fullscreen
    ? null
    : widthIn({ editorHidden: !editorHidden, fullscreen })
  const pageLayout = useMemo<PageLayout>(
    () => continuous(maxWidth) ?? A4,
    [maxWidth],
  )
  const prefetchPageLayout = useMemo(
    () => continuous(prefetchWidth),
    [prefetchWidth],
  )
  return {
    view,
    fullscreen,
    setFullscreen,
    setView,
    scoreOrder,
    setScoreOrder,
    setContainerWidth,
    setEditorHidden,
    setEditorPaneWidth,
    pageLayout,
    prefetchPageLayout,
  }
}
