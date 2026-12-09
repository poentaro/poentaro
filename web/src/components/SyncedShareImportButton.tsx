import * as AlertDialog from '@radix-ui/react-alert-dialog'
import { CopyIcon } from '@radix-ui/react-icons'
import { TooltipButton } from './ToolbarTooltip'
import './FileDialogs.css'

interface SyncedShareImportButtonProps {
  item: 'score' | 'folder'
  disabled: boolean
  onImport: () => void
}

export function SyncedShareImportButton({
  item,
  disabled,
  onImport,
}: SyncedShareImportButtonProps) {
  return (
    <AlertDialog.Root>
      <AlertDialog.Trigger asChild>
        <TooltipButton
          type="button"
          className="preview-export-btn"
          aria-label="Import a copy"
          tooltip="Import a copy"
          disabled={disabled}
        >
          <CopyIcon aria-hidden="true" />
          <span className="header-action-label">Import a copy</span>
        </TooltipButton>
      </AlertDialog.Trigger>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="file-dialog-overlay" />
        <AlertDialog.Content className="file-dialog">
          <div className="file-dialog-header">
            <AlertDialog.Title className="file-dialog-title">
              Import a copy of this {item}?
            </AlertDialog.Title>
          </div>
          <div className="file-dialog-body">
            <AlertDialog.Description className="file-dialog-hint">
              This saves an editable copy to your files. Your copy won’t receive
              updates from the owner.
            </AlertDialog.Description>
          </div>
          <div className="file-dialog-footer">
            <AlertDialog.Cancel className="file-dialog-button">
              Keep viewing
            </AlertDialog.Cancel>
            <AlertDialog.Action
              className="file-dialog-button file-dialog-button--primary"
              disabled={disabled}
              onClick={onImport}
            >
              Import copy
            </AlertDialog.Action>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  )
}
