import * as AlertDialog from '@radix-ui/react-alert-dialog'
import { useRef, useState } from 'react'

interface ScoreInputCancelConfirmProps {
  open: boolean
  container: HTMLElement | null
  rhythm: boolean
  onKeep: () => void
  onDiscard: () => void
  restoreFocus: HTMLElement | null
}

export function ScoreInputCancelConfirm({
  open,
  container,
  rhythm,
  onKeep,
  onDiscard,
  restoreFocus,
}: ScoreInputCancelConfirmProps) {
  return (
    <AlertDialog.Root open={open} onOpenChange={(next) => !next && onKeep()}>
      <AlertDialog.Portal container={container}>
        <AlertDialog.Overlay className="score-input-overlay score-input-overlay--pane" />
        <AlertDialog.Content
          className="score-input-dialog score-input-dialog--pane score-input-cancel-confirm"
          onCloseAutoFocus={(event) => {
            event.preventDefault()
            const target = restoreFocus?.isConnected ? restoreFocus : container
            target?.focus({ preventScroll: true })
          }}
        >
          <AlertDialog.Title>
            {rhythm ? 'Cancel rhythm recording?' : 'Cancel pitch entry?'}
          </AlertDialog.Title>
          <AlertDialog.Description>
            {rhythm
              ? 'Any unapplied rhythm recording will be discarded.'
              : 'Any unapplied pitch changes will be discarded.'}
          </AlertDialog.Description>
          <div className="score-input-actions">
            <AlertDialog.Cancel className="preview-export-btn">
              Keep editing
            </AlertDialog.Cancel>
            <button
              type="button"
              className="preview-export-btn"
              onClick={onDiscard}
            >
              Discard
            </button>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  )
}

export function useScoreInputCancel() {
  const [open, setOpen] = useState(false)
  const invoker = useRef<HTMLElement | null>(null)
  return {
    open,
    request(nextOpen: boolean) {
      if (nextOpen) return
      invoker.current =
        document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null
      setOpen(true)
    },
    keep: () => setOpen(false),
    invoker,
  }
}
