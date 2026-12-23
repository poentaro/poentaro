import * as Dialog from '@radix-ui/react-dialog'
import './FileDialogs.css'

export interface DangerConfirmDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  message?: string
  confirmLabel: string
  onConfirm: () => void
}

/** Asks before a destructive action. It can open on top of another dialog. */
export function DangerConfirmDialog({
  open,
  onOpenChange,
  title,
  message,
  confirmLabel,
  onConfirm,
}: DangerConfirmDialogProps) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="file-dialog-overlay file-dialog-overlay--confirm" />
        <Dialog.Content
          className="file-dialog file-dialog--confirm"
          aria-describedby={undefined}
        >
          <div className="file-dialog-header">
            <Dialog.Title className="file-dialog-title">{title}</Dialog.Title>
            <Dialog.Close className="file-dialog-close" aria-label="Close">
              ×
            </Dialog.Close>
          </div>
          {message ? (
            <div className="file-dialog-body">
              <p className="file-dialog-warn-box">{message}</p>
            </div>
          ) : null}
          <div className="file-dialog-footer">
            <button
              type="button"
              className="file-dialog-button"
              onClick={() => onOpenChange(false)}
            >
              Cancel
            </button>
            <button
              type="button"
              className="file-dialog-button file-dialog-button--danger"
              onClick={() => {
                onOpenChange(false)
                onConfirm()
              }}
            >
              {confirmLabel}
            </button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
