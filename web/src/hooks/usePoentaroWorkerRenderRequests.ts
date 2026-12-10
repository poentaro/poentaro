import type { RefObject } from 'react'
import { useCallback, useEffect, useRef } from 'react'
import type { PageLayout, ScoreOrder, SvgDocument } from '../poentaroWasm'
import type {
  Diagnostic,
  MeasureSelection,
  MeasureSpan,
  ResolvedPartVisibility,
  SequenceSelection,
} from '../types'
import type { Notation } from '../worker/messages'
import type { WorkerRequest } from '../worker/poentaro.worker'
import type { RenderedPreview, RenderResultCache } from './renderResultCache'
import { measureRangeInSpanWithReveal } from './workerHelpers'

interface UsePoentaroWorkerRenderRequestsParams {
  workerRef: RefObject<Worker | null>
  sourceRef: RefObject<string>
  source: string
  activeFile: string
  debounceMs: number
  visibility: ResolvedPartVisibility
  /** The preview's notation; the ABC view renders letter names. */
  notation: Notation
  /** A4 pages, or max view's continuous page (`usePreviewLayout`). */
  pageLayout: PageLayout
  /** Rendered ahead once edits pause, and kept on the page. */
  prefetchPageLayout: PageLayout | null
  /** Whether the worker has the fonts it measures text with. Renders before
   * then estimate text widths, so their arrival renders again. */
  layoutFontsLoaded: boolean
  scoreOrder: ScoreOrder
  setDocuments: (value: SvgDocument[]) => void
  setNextWavUrl: (value: string | null) => void
  setNextMp3Url: (value: string | null) => void
  setDiagnostics: (value: Diagnostic[]) => void
  setPartsLoading: (value: boolean) => void
  partsRequestIdRef: RefObject<number>
  latestPartsIdRef: RefObject<number>
  setRendering: (value: boolean) => void
  requestedFileRef: RefObject<{ name: string; source: string } | null>
  renderRequestIdRef: RefObject<number>
  latestRenderIdRef: RefObject<number>
  renderResultCache: RenderResultCache
  /** Shows a finished render, as the worker's answer would. */
  applyRender: (result: RenderedPreview) => void
  selectedMeasureRange: MeasureSelection | null
  setSelectedMeasureRange: (value: MeasureSelection | null) => void
  setHighlightedDocuments: (value: SvgDocument[]) => void
  highlightRenderRequestIdRef: RefObject<number>
  latestHighlightRenderIdRef: RefObject<number>
  measureSpans: MeasureSpan[]
  measureSpansRef: RefObject<MeasureSpan[]>
  measureSpansRequestIdRef: RefObject<number>
  latestMeasureSpansIdRef: RefObject<number>
  noteSpansRequestIdRef: RefObject<number>
  latestNoteSpansIdRef: RefObject<number>
  lyricSpansRequestIdRef: RefObject<number>
  latestLyricSpansIdRef: RefObject<number>
  cursorOffsetTimerRef: RefObject<number | null>
  lastSelectionRef: RefObject<{
    start: number
    end: number
    isEmpty: boolean
    revealLine: number
    measureRanges?: { start: number; end: number }[]
    sequenceSelection?: SequenceSelection
  } | null>
}

/** How long edits must pause before the other max-view width is rendered
 * ahead, so typing never pays for a second render per keystroke. */
const PREFETCH_IDLE_MS = 800

/** Debounced worker requests that keep parts, rendered documents, highlighted documents and
 * measure spans in sync with the current source, plus the selection-to-measure-range mapping. */
export function usePoentaroWorkerRenderRequests({
  workerRef,
  sourceRef,
  source,
  activeFile,
  debounceMs,
  visibility,
  notation,
  pageLayout,
  prefetchPageLayout,
  layoutFontsLoaded,
  scoreOrder,
  setDocuments,
  setNextWavUrl,
  setNextMp3Url,
  setDiagnostics,
  setPartsLoading,
  partsRequestIdRef,
  latestPartsIdRef,
  setRendering,
  requestedFileRef,
  renderRequestIdRef,
  latestRenderIdRef,
  renderResultCache,
  applyRender,
  selectedMeasureRange,
  setSelectedMeasureRange,
  setHighlightedDocuments,
  highlightRenderRequestIdRef,
  latestHighlightRenderIdRef,
  measureSpans,
  measureSpansRef,
  measureSpansRequestIdRef,
  latestMeasureSpansIdRef,
  noteSpansRequestIdRef,
  latestNoteSpansIdRef,
  lyricSpansRequestIdRef,
  latestLyricSpansIdRef,
  cursorOffsetTimerRef,
  lastSelectionRef,
}: UsePoentaroWorkerRenderRequestsParams) {
  // Tracks whether the selection behind the current `selectedMeasureRange`
  // is a bare caret (0-length) rather than a highlighted range. Kept
  // separate from `selectedMeasureRange` itself, which other consumers
  // (the play-selection button, the selected-range badge) still need
  // populated for a real text selection — only the preview's amber
  // measure-background rect is gated on this.
  const measureRangeIsCaretOnlyRef = useRef(true)

  // biome-ignore lint/correctness/useExhaustiveDependencies: activeFile is intentional trigger
  useEffect(() => {
    setDocuments([])
    setNextWavUrl(null)
    setNextMp3Url(null)
    setDiagnostics([])
  }, [activeFile, setNextWavUrl, setNextMp3Url])

  // biome-ignore lint/correctness/useExhaustiveDependencies: source is intentional trigger
  useEffect(() => {
    setSelectedMeasureRange(null)
  }, [source])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/partsRequestIdRef/latestPartsIdRef are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker) return

    const id = ++partsRequestIdRef.current
    latestPartsIdRef.current = id
    setPartsLoading(true)

    const timer = window.setTimeout(() => {
      const payload: WorkerRequest = { type: 'listParts', source, id }
      worker.postMessage(payload)
    }, debounceMs)

    return () => window.clearTimeout(timer)
  }, [source, debounceMs])

  // Runs before the render below, which then asks the worker again.
  // biome-ignore lint/correctness/useExhaustiveDependencies: renderResultCache is a stable ref passed in as a param
  useEffect(() => {
    if (layoutFontsLoaded) renderResultCache.clear()
  }, [layoutFontsLoaded])

  // biome-ignore lint/correctness/useExhaustiveDependencies: activeFile triggers re-render after rename (content unchanged but activeFile changes), and layoutFontsLoaded once the fonts land; workerRef/renderRequestIdRef/latestRenderIdRef are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker) return

    const id = ++renderRequestIdRef.current
    latestRenderIdRef.current = id
    requestedFileRef.current = { name: activeFile, source }
    const inputs = { source, visibility, notation, pageLayout, scoreOrder }
    const cached = renderResultCache.get(inputs)
    if (cached) {
      applyRender(cached)
      return
    }
    setRendering(true)
    renderResultCache.request(id, inputs)
    worker.postMessage({
      type: 'render',
      id,
      ...inputs,
    } satisfies WorkerRequest)
  }, [
    source,
    activeFile,
    visibility,
    notation,
    pageLayout,
    scoreOrder,
    layoutFontsLoaded,
  ])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/renderRequestIdRef/renderResultCache are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker || !prefetchPageLayout) return
    const inputs = {
      source,
      visibility,
      notation,
      pageLayout: prefetchPageLayout,
      scoreOrder,
    }
    if (renderResultCache.get(inputs)) return
    const timer = window.setTimeout(() => {
      // Its own id, never the latest: the answer is kept, not shown.
      const id = ++renderRequestIdRef.current
      renderResultCache.request(id, inputs)
      worker.postMessage({
        type: 'prefetchRender',
        id,
        ...inputs,
      } satisfies WorkerRequest)
    }, PREFETCH_IDLE_MS)
    return () => window.clearTimeout(timer)
  }, [
    source,
    visibility,
    notation,
    prefetchPageLayout,
    scoreOrder,
    layoutFontsLoaded,
  ])

  // biome-ignore lint/correctness/useExhaustiveDependencies: lastSelectionRef/cursorOffsetTimerRef/measureSpansRef are stable refs passed in as params
  const notifySelection = useCallback(
    (
      startLine: number,
      endLine: number,
      isEmpty: boolean,
      revealLine: number = startLine,
      measureRanges?: { start: number; end: number }[],
      immediate = false,
      sequenceSelection?: SequenceSelection,
    ) => {
      lastSelectionRef.current = {
        start: startLine,
        end: endLine,
        isEmpty,
        revealLine,
        measureRanges,
        sequenceSelection,
      }
      if (cursorOffsetTimerRef.current !== null) {
        window.clearTimeout(cursorOffsetTimerRef.current)
      }
      const apply = () => {
        cursorOffsetTimerRef.current = null
        measureRangeIsCaretOnlyRef.current = isEmpty
        setSelectedMeasureRange(
          measureRangeInSpanWithReveal(
            measureSpansRef.current,
            startLine,
            endLine,
            revealLine,
            measureRanges,
            sequenceSelection,
          ),
        )
      }
      if (immediate) {
        apply()
        return
      }
      cursorOffsetTimerRef.current = window.setTimeout(apply, debounceMs)
    },
    [debounceMs],
  )

  // biome-ignore lint/correctness/useExhaustiveDependencies: lastSelectionRef is a stable ref passed in as a param
  useEffect(() => {
    const sel = lastSelectionRef.current
    if (!sel) return
    measureRangeIsCaretOnlyRef.current = sel.isEmpty
    setSelectedMeasureRange(
      measureRangeInSpanWithReveal(
        measureSpans,
        sel.start,
        sel.end,
        sel.revealLine,
        sel.measureRanges,
        sel.sequenceSelection,
      ),
    )
  }, [measureSpans])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/sourceRef/highlightRenderRequestIdRef/latestHighlightRenderIdRef are stable refs passed in as params
  useEffect(() => {
    // A `sequence` chain selection carries its own exact disjoint
    // highlight ranges (`highlightRanges`, from `computeSequenceSelectionMeasureRanges`)
    // — bypassing the caret-only gate below entirely, since it's the only
    // caller that ever needs a real (non-caret) range highlighted. Every
    // other range selection (section jumps, note/lyric range-select, plain
    // Monaco text selection) keeps today's behavior: only a bare caret gets
    // the amber measure-background highlight; a real selection still
    // populates `selectedMeasureRange` for playback/badge purposes, but
    // shouldn't paint this background.
    const highlightRanges =
      selectedMeasureRange?.highlightRanges ??
      (measureRangeIsCaretOnlyRef.current && selectedMeasureRange
        ? [{ start: selectedMeasureRange.start, end: selectedMeasureRange.end }]
        : null)
    if (!highlightRanges) {
      latestHighlightRenderIdRef.current = ++highlightRenderRequestIdRef.current
      setHighlightedDocuments([])
      return
    }
    const worker = workerRef.current
    if (!worker) return
    const id = ++highlightRenderRequestIdRef.current
    latestHighlightRenderIdRef.current = id
    worker.postMessage({
      type: 'renderWithHighlightRange',
      source: sourceRef.current,
      id,
      ranges: highlightRanges,
      sequenceEntries: selectedMeasureRange?.sequenceSelection?.entryRanges,
      visibility,
      notation,
      pageLayout,
      scoreOrder,
    } satisfies WorkerRequest)
  }, [selectedMeasureRange, visibility, notation, pageLayout, scoreOrder])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/measureSpansRequestIdRef/latestMeasureSpansIdRef are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker) return

    const id = ++measureSpansRequestIdRef.current
    latestMeasureSpansIdRef.current = id

    const timer = window.setTimeout(() => {
      worker.postMessage({
        type: 'listMeasureSpans',
        source,
        id,
      } satisfies WorkerRequest)
    }, debounceMs)

    return () => window.clearTimeout(timer)
  }, [source, debounceMs])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/noteSpansRequestIdRef/latestNoteSpansIdRef are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker) return

    const id = ++noteSpansRequestIdRef.current
    latestNoteSpansIdRef.current = id

    const timer = window.setTimeout(() => {
      worker.postMessage({
        type: 'listNoteSpans',
        source,
        id,
        visibility,
      } satisfies WorkerRequest)
    }, debounceMs)

    return () => window.clearTimeout(timer)
  }, [source, debounceMs, visibility])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/lyricSpansRequestIdRef/latestLyricSpansIdRef are stable refs passed in as params
  useEffect(() => {
    const worker = workerRef.current
    if (!worker) return

    const id = ++lyricSpansRequestIdRef.current
    latestLyricSpansIdRef.current = id

    const timer = window.setTimeout(() => {
      worker.postMessage({
        type: 'listLyricSpans',
        source,
        id,
        visibility,
      } satisfies WorkerRequest)
    }, debounceMs)

    return () => window.clearTimeout(timer)
  }, [source, debounceMs, visibility])

  return { notifySelection }
}
