import * as Dialog from '@radix-ui/react-dialog'
import { ChatBubbleIcon } from '@radix-ui/react-icons'
import { useState } from 'react'
import { useWasmReady } from '../hooks/useWasmReady'
import { poentaroWasm } from '../poentaroWasm'
import type { MeasureSelection } from '../types'
import { EditorToolbarButton } from './EditorToolbarButton'
import './FileDialogs.css'

interface MeasureRemarkButtonProps {
  source: string
  selection: MeasureSelection | null
  readOnly: boolean
  onApply: (source: string) => void
}

export function MeasureRemarkButton({
  source,
  selection,
  readOnly,
  onApply,
}: MeasureRemarkButtonProps) {
  const ready = useWasmReady()
  const measure =
    selection && selection.start === selection.end ? selection.start : undefined
  const [draft, setDraft] = useState<{
    source: string
    measure: number
    text: string
  } | null>(null)
  const [error, setError] = useState(false)
  const open = !readOnly && draft?.source === source
  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) setDraft(null)
      }}
    >
      <EditorToolbarButton
        label="Measure remark"
        icon={<ChatBubbleIcon />}
        disabled={!ready || readOnly || measure === undefined}
        onClick={() => {
          if (measure === undefined) return
          const text = poentaroWasm().measureAnnotation(source, measure)
          if (text === undefined) return
          setError(false)
          setDraft({ source, measure, text })
        }}
      />
      {draft && open && (
        <Dialog.Portal>
          <Dialog.Overlay className="file-dialog-overlay" />
          <Dialog.Content className="file-dialog" aria-describedby={undefined}>
            <form
              onSubmit={(event) => {
                event.preventDefault()
                const next = poentaroWasm().setMeasureAnnotation(
                  source,
                  draft.measure,
                  draft.text,
                )
                if (next === undefined) {
                  setError(true)
                  return
                }
                setDraft(null)
                if (next !== source) onApply(next)
              }}
            >
              <div className="file-dialog-header">
                <Dialog.Title className="file-dialog-title">
                  Measure {draft.measure + 1} remark
                </Dialog.Title>
              </div>
              <div className="file-dialog-body">
                <input
                  aria-label="Remark"
                  aria-invalid={error}
                  className="file-dialog-input"
                  value={draft.text}
                  onChange={(event) => {
                    setError(false)
                    setDraft({ ...draft, text: event.target.value })
                  }}
                />
                {error && (
                  <p role="alert">Use a single line without double quotes.</p>
                )}
              </div>
              <div className="file-dialog-footer">
                <Dialog.Close asChild>
                  <button type="button" className="file-dialog-button">
                    Cancel
                  </button>
                </Dialog.Close>
                <button type="submit" className="file-dialog-button">
                  {draft.text.trim() ? 'Save' : 'Clear remark'}
                </button>
              </div>
            </form>
          </Dialog.Content>
        </Dialog.Portal>
      )}
    </Dialog.Root>
  )
}
