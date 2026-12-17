import { useRef } from 'react'
import { flushSync } from 'react-dom'
import { fileIdForName, loadedText } from '../fileStore'
import type { PoentaroWorkerState } from './usePoentaroWorkerTypes'
import type { UseStorageBackendResult } from './useStorageBackendResult'

interface ScoreFormattingOptions
  extends Pick<PoentaroWorkerState, 'formatScore'> {
  source: string
  readOnly: boolean
}

export function useScoreFormatting(
  { backend, store, setStore, forceSave }: UseStorageBackendResult,
  { formatScore, source, readOnly }: ScoreFormattingOptions,
) {
  const active = store.active
  const fileId = fileIdForName(store, active)
  const target = useRef({ backend, fileId, active, readOnly })
  target.current = { backend, fileId, active, readOnly }

  const format = async (mode: Parameters<typeof formatScore>[1]) => {
    if (readOnly) return
    const formatted = await formatScore(source, mode).catch(() => source)
    const current = target.current
    if (
      current.readOnly ||
      current.backend !== backend ||
      current.fileId !== fileId ||
      current.active !== active
    )
      return

    const applyFormatting = () => {
      if (formatted === source) return
      setStore((prev) =>
        prev.active === active &&
        fileIdForName(prev, active) === fileId &&
        loadedText(prev, active) === source
          ? backend.updateActiveContent(prev, formatted)
          : prev,
      )
    }
    if (mode === 'save') {
      // The explicit save reads the committed store. Publish the formatting
      // first so a delayed React render cannot leave it pending for autosave.
      flushSync(applyFormatting)
      forceSave()
    } else {
      applyFormatting()
    }
  }

  return {
    handleFormatScore: () => void format('manual'),
    handleKeyboardSave: () => void format('save'),
  }
}
