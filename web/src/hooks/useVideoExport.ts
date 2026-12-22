import { type RefObject, useCallback, useEffect, useRef, useState } from 'react'
import type { ExportExcerpt, ScoreVideo, VideoShape } from '../poentaroWasm'
import type { ResolvedPartVisibility } from '../types'
import type { VideoEncoderResponse } from '../video/videoEncoder.worker'
import type { VideoProgress } from '../video/videoProgress'
import type { Notation } from '../worker/messages'
import type { WorkerRequest, WorkerResponse } from '../worker/poentaro.worker'
import { objectUrlForBytes, videoFilenameFromActiveFile } from './workerHelpers'

export type VideoExportStatus =
  | { type: 'closed' }
  | { type: 'choosing' }
  | { type: 'exporting'; progress: VideoProgress }
  | {
      type: 'done'
      url: string
      filename: string
      width: number
      height: number
    }
  | { type: 'failed'; message: string }

export interface VideoSelection {
  excerpt: ExportExcerpt
  label: string
}

export interface VideoExport {
  status: VideoExportStatus
  /** Opens the dialog for the whole score, or for only the measures of
   * `selection`, whose `label` suffixes the file. */
  open: (selection?: VideoSelection) => void
  start: (shape: VideoShape) => void
  /** Cancels an export still running. */
  close: () => void
}

interface UseVideoExportParams {
  workerRef: RefObject<Worker | null>
  sourceRef: RefObject<string>
  activeFileRef: RefObject<string>
  filenameLabelsRef: RefObject<string[] | undefined>
  visibility: ResolvedPartVisibility
  notation: Notation
}

let lastRequestId = 0

function requestVideo(
  worker: Worker,
  request: Omit<Extract<WorkerRequest, { type: 'generateVideo' }>, 'id'>,
  signal: AbortSignal,
  onProgress: (progress: VideoProgress) => void,
): Promise<ScoreVideo> {
  const id = ++lastRequestId
  return new Promise((resolve, reject) => {
    const settled = new AbortController()
    const onMessage = ({ data }: MessageEvent<WorkerResponse>) => {
      if (
        data.type !== 'video' &&
        data.type !== 'videoProgress' &&
        data.type !== 'videoErr'
      )
        return
      if (data.id !== id) return
      if (data.type === 'videoProgress') {
        onProgress(data.progress)
        return
      }
      settled.abort()
      if (data.type === 'video') resolve(data.video)
      else reject(new Error(data.message))
    }
    worker.addEventListener('message', onMessage, {
      signal: AbortSignal.any([signal, settled.signal]),
    })
    worker.postMessage({ ...request, id } satisfies WorkerRequest)
  })
}

function encode(
  video: ScoreVideo,
  signal: AbortSignal,
  onProgress: (progress: VideoProgress) => void,
): Promise<ArrayBuffer> {
  const encoder = new Worker(
    new URL('../video/videoEncoder.worker.ts', import.meta.url),
    { type: 'module' },
  )
  signal.addEventListener('abort', () => encoder.terminate())
  return new Promise<ArrayBuffer>((resolve, reject) => {
    encoder.onmessage = ({ data }: MessageEvent<VideoEncoderResponse>) => {
      if (data.type === 'progress') onProgress(data.progress)
      else if (data.type === 'done') resolve(data.mp4)
      else reject(new Error(data.message))
    }
    encoder.onerror = (event) => reject(new Error(event.message))
    encoder.postMessage(video, { transfer: [video.wav.buffer] })
  }).finally(() => encoder.terminate())
}

export function useVideoExport({
  workerRef,
  sourceRef,
  activeFileRef,
  filenameLabelsRef,
  visibility,
  notation,
}: UseVideoExportParams): VideoExport {
  const [status, setStatus] = useState<VideoExportStatus>({ type: 'closed' })
  const runRef = useRef<AbortController | null>(null)
  const selectionRef = useRef<VideoSelection | undefined>(undefined)
  const urlRef = useRef<string | null>(null)

  const discard = useCallback(() => {
    runRef.current?.abort()
    runRef.current = null
    if (urlRef.current) URL.revokeObjectURL(urlRef.current)
    urlRef.current = null
  }, [])
  useEffect(() => discard, [discard])

  const close = useCallback(() => {
    discard()
    setStatus({ type: 'closed' })
  }, [discard])

  const open = useCallback((selection?: VideoSelection) => {
    selectionRef.current = selection
    setStatus({ type: 'choosing' })
  }, [])

  const start = useCallback(
    async (shape: VideoShape) => {
      const worker = workerRef.current
      if (!worker) return
      discard()
      const run = new AbortController()
      runRef.current = run
      const selection = selectionRef.current
      const filename = videoFilenameFromActiveFile(activeFileRef.current, [
        ...(filenameLabelsRef.current ?? []),
        ...(selection ? [selection.label] : []),
      ])
      const update = (next: VideoExportStatus) => {
        if (!run.signal.aborted) setStatus(next)
      }
      const onProgress = (progress: VideoProgress) =>
        update({ type: 'exporting', progress })
      onProgress({ stage: 'sound' })
      try {
        const video = await requestVideo(
          worker,
          {
            type: 'generateVideo',
            source: sourceRef.current,
            visibility,
            shape,
            notation,
            excerpt: selection?.excerpt,
          },
          run.signal,
          onProgress,
        )
        const mp4 = await encode(video, run.signal, onProgress)
        if (run.signal.aborted) return
        urlRef.current = objectUrlForBytes(mp4, 'video/mp4')
        update({
          type: 'done',
          url: urlRef.current,
          filename,
          width: video.frameWidthPx,
          height: video.frameHeightPx,
        })
      } catch (error) {
        update({
          type: 'failed',
          message: error instanceof Error ? error.message : String(error),
        })
      }
    },
    [
      workerRef,
      sourceRef,
      activeFileRef,
      filenameLabelsRef,
      visibility,
      notation,
      discard,
    ],
  )

  return { status, open, start, close }
}
