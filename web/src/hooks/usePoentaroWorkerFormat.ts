import type { RefObject } from 'react'
import { useCallback } from 'react'
import type { ScoreFormatMode } from '../poentaroWasm'
import type { WorkerRequest } from '../worker/poentaro.worker'

interface UsePoentaroWorkerFormatParams {
  workerRef: RefObject<Worker | null>
  formatScoreRequestIdRef: RefObject<number>
  pendingFormatScoreRequestsRef: RefObject<
    Map<number, (source: string) => void>
  >
}

/** Bounds the wait for the formatter so a stalled worker cannot block saving. */
export function usePoentaroWorkerFormat({
  workerRef,
  formatScoreRequestIdRef,
  pendingFormatScoreRequestsRef,
}: UsePoentaroWorkerFormatParams) {
  const formatScore = useCallback(
    (source: string, mode: ScoreFormatMode) =>
      new Promise<string>((resolve) => {
        const worker = workerRef.current
        if (!worker) {
          resolve(source)
          return
        }
        const id = ++formatScoreRequestIdRef.current
        const pending = pendingFormatScoreRequestsRef.current
        const timeout = setTimeout(() => {
          pending.delete(id)
          resolve(source)
        }, 2_000)
        pending.set(id, (formatted) => {
          clearTimeout(timeout)
          resolve(formatted)
        })
        worker.postMessage({
          type: 'formatScore',
          source,
          mode,
          id,
        } satisfies WorkerRequest)
      }),
    [workerRef, formatScoreRequestIdRef, pendingFormatScoreRequestsRef],
  )

  return { formatScore }
}
