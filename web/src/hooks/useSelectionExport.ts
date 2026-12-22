import { type RefObject, useCallback, useEffect, useState } from 'react'
import type { ExportExcerpt, ScoreOrder } from '../poentaroWasm'
import type {
  Diagnostic,
  MeasureSelection,
  ResolvedPartVisibility,
} from '../types'
import { measureLabel } from '../utils/measureLabel'
import type {
  Notation,
  WorkerRequest,
  WorkerResponse,
} from '../worker/messages'
import type { SelectionExportFormat } from '../worker/selectionExportMessages'
import { selectionExcerpt } from './selectionExcerpt'
import type { PreviewSelectionPlayback } from './useMeasureRangeSelection'
import type { SelectedSequenceRange } from './useSequenceNavigation'
import type { VideoExport } from './useVideoExport'
import {
  baseNameFromActiveFile,
  objectUrlForBytes,
  postAfterPaint,
  withLabelsSuffix,
} from './workerHelpers'

/** Exports only the measures Play Selection plays (see `selectionExcerpt`). */
export interface SelectionExport {
  /** The selected measures, as the Play button names them; `null` when
   * nothing is selected. Titles the menu section and suffixes the files. */
  label: string | null
  /** The format being exported, if any. */
  exporting: SelectionExportFormat | null
  export: (format: SelectionExportFormat) => void
  exportVideo: () => void
}

const FILES: Record<
  SelectionExportFormat,
  { extension: string; type: string }
> = {
  pdf: { extension: 'pdf', type: 'application/pdf' },
  midi: { extension: 'mid', type: 'audio/midi' },
  wav: { extension: 'wav', type: 'audio/wav' },
  mp3: { extension: 'mp3', type: 'audio/mpeg' },
}

interface UseSelectionExportParams {
  workerRef: RefObject<Worker | null>
  sourceRef: RefObject<string>
  activeFileRef: RefObject<string>
  filenameLabelsRef: RefObject<string[] | undefined>
  visibility: ResolvedPartVisibility
  notation: Notation
  scoreOrder: ScoreOrder
  selectedMeasureRange: MeasureSelection | null
  selectedSequenceRangeRef: RefObject<SelectedSequenceRange | null>
  previewSelectionPlaybackRef: RefObject<PreviewSelectionPlayback>
  requestDownload: (url: string, filename: string, revoke: boolean) => void
  setDiagnostics: (diagnostics: Diagnostic[]) => void
  videoExport: VideoExport
}

let lastRequestId = 0

export function useSelectionExport({
  workerRef,
  sourceRef,
  activeFileRef,
  filenameLabelsRef,
  visibility,
  notation,
  scoreOrder,
  selectedMeasureRange,
  selectedSequenceRangeRef,
  previewSelectionPlaybackRef,
  requestDownload,
  setDiagnostics,
  videoExport,
}: UseSelectionExportParams): SelectionExport {
  const [pending, setPending] = useState<{
    id: number
    format: SelectionExportFormat
    label: string
  } | null>(null)

  // biome-ignore lint/correctness/useExhaustiveDependencies: the selection refs are stable refs read at call time
  const selection = useCallback(
    (): { excerpt: ExportExcerpt; label: string } | null =>
      selectedMeasureRange && {
        excerpt: selectionExcerpt(
          selectedMeasureRange,
          selectedSequenceRangeRef.current,
          previewSelectionPlaybackRef.current,
        ).excerpt,
        label: measureLabel(selectedMeasureRange),
      },
    [selectedMeasureRange],
  )

  const exportSelection = useCallback(
    (format: SelectionExportFormat) => {
      const worker = workerRef.current
      const selected = selection()
      if (!worker || !selected || pending) return
      const id = ++lastRequestId
      setPending({ id, format, label: selected.label })
      postAfterPaint(worker, {
        type: 'exportSelection',
        id,
        format,
        source: sourceRef.current,
        excerpt: selected.excerpt,
        visibility,
        notation,
        scoreOrder,
      } satisfies WorkerRequest)
    },
    [
      workerRef,
      sourceRef,
      selection,
      pending,
      visibility,
      notation,
      scoreOrder,
    ],
  )

  useEffect(() => {
    const worker = workerRef.current
    if (!worker || !pending) return
    const onMessage = ({ data }: MessageEvent<WorkerResponse>) => {
      if (data.type !== 'selectionExport' && data.type !== 'selectionExportErr')
        return
      if (data.id !== pending.id) return
      setPending(null)
      if (data.type === 'selectionExportErr') {
        setDiagnostics(data.diagnostics)
        return
      }
      const file = FILES[pending.format]
      requestDownload(
        objectUrlForBytes(data.bytes, file.type),
        withLabelsSuffix(
          `${baseNameFromActiveFile(activeFileRef.current)}.${file.extension}`,
          [...(filenameLabelsRef.current ?? []), pending.label],
        ),
        true,
      )
    }
    worker.addEventListener('message', onMessage)
    return () => worker.removeEventListener('message', onMessage)
  }, [
    workerRef,
    pending,
    activeFileRef,
    filenameLabelsRef,
    requestDownload,
    setDiagnostics,
  ])

  const exportVideo = useCallback(() => {
    const selected = selection()
    if (selected) videoExport.open(selected)
  }, [selection, videoExport])

  return {
    label: selectedMeasureRange && measureLabel(selectedMeasureRange),
    exporting: pending?.format ?? null,
    export: exportSelection,
    exportVideo,
  }
}
