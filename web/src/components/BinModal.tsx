import * as Dialog from '@radix-ui/react-dialog'
import { CounterClockwiseClockIcon, TrashIcon } from '@radix-ui/react-icons'
import { type ReactElement, useEffect, useState } from 'react'
import { displayFileName } from '../fileStore'
import type { BinOperations } from '../hooks/useFileOperations'
import type { BinEntry } from '../poentaroWasm'
import { DangerConfirmDialog } from './DangerConfirmDialog'
import { TooltipButton } from './ToolbarTooltip'
import './BinModal.css'

export interface BinModalProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Binned files with their original locations, from Rust (`binEntries`). */
  entries: BinEntry[]
  operations: BinOperations
}

const overlayStyle: React.CSSProperties = {
  position: 'fixed',
  inset: 0,
  background: 'rgba(0,0,0,0.35)',
  zIndex: 1000,
}

const contentStyle: React.CSSProperties = {
  position: 'fixed',
  top: '50%',
  left: '50%',
  transform: 'translate(-50%, -50%)',
  background: '#fff',
  border: '1px solid #ddd',
  borderRadius: '6px',
  boxShadow: '0 8px 32px rgba(0,0,0,0.16)',
  zIndex: 1001,
  minWidth: '320px',
  maxWidth: '90vw',
  maxHeight: '80vh',
  display: 'flex',
  flexDirection: 'column',
  fontFamily: 'var(--mono, monospace)',
}

const headerStyle: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'space-between',
  padding: '12px 16px',
  borderBottom: '1px solid #eee',
}

const bodyStyle: React.CSSProperties = {
  overflowY: 'auto',
  flex: 1,
  padding: '8px 0',
}

/** One icon button of a bin row, showing the shared spinner while `pending`. */
function BinItemButton({
  className,
  tooltip,
  label,
  icon,
  pending,
  disabled,
  onClick,
}: {
  className: string
  tooltip: string
  label: string
  icon: ReactElement
  pending: boolean
  disabled: boolean
  onClick: () => void
}) {
  return (
    <TooltipButton
      type="button"
      role="menuitem"
      className={`file-tab-bar-bin-action ${className}`}
      tooltip={tooltip}
      aria-label={label}
      onClick={onClick}
      disabled={disabled}
    >
      {pending ? (
        <span className="file-tab-bar-spinner" aria-hidden="true" />
      ) : (
        icon
      )}
    </TooltipButton>
  )
}

/** Auto-closes once the last entry has been restored or deleted — otherwise the modal
 * would sit open with an empty list, its overlay still blocking interaction
 * with the rest of the page. */
export function BinModal({
  open,
  onOpenChange,
  entries,
  operations: { onRestore, restoringName, onDelete, deletingName },
}: BinModalProps) {
  const [confirmingDelete, setConfirmingDelete] = useState<BinEntry | null>(
    null,
  )

  useEffect(() => {
    if (open && entries.length === 0) onOpenChange(false)
  }, [open, entries.length, onOpenChange])

  const isBusy = ({ key }: BinEntry) =>
    restoringName === key || deletingName === key

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay style={overlayStyle} />
        <Dialog.Content data-testid="bin-modal" style={contentStyle}>
          <div style={headerStyle}>
            <Dialog.Title
              style={{ margin: 0, fontSize: '14px', fontWeight: 600 }}
            >
              Bin
            </Dialog.Title>
            <Dialog.Close
              style={{
                background: 'none',
                border: 'none',
                cursor: 'pointer',
                fontSize: '16px',
                color: '#666',
                lineHeight: 1,
                padding: '2px 4px',
              }}
            >
              ×
            </Dialog.Close>
          </div>
          <div style={bodyStyle}>
            <div className="file-tab-bar-bin-items" role="menu">
              {entries.map((entry) => (
                <div key={entry.key} className="file-tab-bar-bin-item">
                  <span className="file-tab-bar-bin-name">
                    {displayFileName(entry.name)}
                  </span>
                  <span className="file-tab-bar-bin-where">
                    {entry.location}
                  </span>
                  <BinItemButton
                    className="file-tab-bar-restore"
                    tooltip="Restore"
                    label={`Restore ${entry.key}`}
                    icon={<CounterClockwiseClockIcon aria-hidden="true" />}
                    pending={restoringName === entry.key}
                    disabled={isBusy(entry)}
                    onClick={() => onRestore(entry.key)}
                  />
                  <BinItemButton
                    className="file-tab-bar-delete-permanently"
                    tooltip="Delete permanently"
                    label={`Delete ${entry.key} permanently`}
                    icon={<TrashIcon aria-hidden="true" />}
                    pending={deletingName === entry.key}
                    disabled={isBusy(entry)}
                    onClick={() => setConfirmingDelete(entry)}
                  />
                </div>
              ))}
            </div>
          </div>
          {confirmingDelete ? (
            <DangerConfirmDialog
              open
              onOpenChange={() => setConfirmingDelete(null)}
              title={`Permanently delete "${displayFileName(confirmingDelete.name)}"?`}
              confirmLabel="Delete permanently"
              onConfirm={() => onDelete(confirmingDelete.key)}
            />
          ) : null}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
