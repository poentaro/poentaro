import * as AlertDialog from '@radix-ui/react-alert-dialog'
import { CopyIcon } from '@radix-ui/react-icons'
import { RefreshCw } from 'lucide-react'
import type { SyncedShareViewerStatus } from '../hooks/useSyncedShareViewer'
import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'
import { TooltipButton } from './ToolbarTooltip'
import './FileDialogs.css'

interface SyncedShareBannerProps {
  status: SyncedShareViewerStatus
  filename: string | null
  /** Name of the shared folder when the link is a folder link. */
  folderName: string | null
  /** True while the viewer's own files are still loading: importing then
   * would not see their names and could clash with them. */
  importDisabled: boolean
  onImport: () => void
  onDiscard: () => void
}

export function SyncedShareBanner({
  status,
  filename,
  folderName,
  importDisabled,
  onImport,
  onDiscard,
}: SyncedShareBannerProps) {
  const canImport = status === 'synced' && (folderName || filename)
  const item = folderName ? 'folder' : 'score'
  return (
    <div className="shared-preview-banner">
      {status === 'synced' && (
        <RefreshCw
          size={16}
          role="img"
          aria-label={folderName ? 'Synced folder' : 'Synced score'}
          className="shared-preview-mobile-label"
        />
      )}
      <p title={folderName ?? filename ?? undefined}>
        {status === 'loading' && 'Loading synced share…'}
        {status === 'synced' && folderName && (
          <>
            <span className="shared-preview-desktop-label">
              Synced folder:{' '}
            </span>
            <strong>{folderName}</strong>
          </>
        )}
        {status === 'synced' && !folderName && (
          <>
            <span className="shared-preview-desktop-label">Synced: </span>
            <strong>{filename}</strong>
          </>
        )}
        {status === 'unreachable' &&
          'Could not load this synced share — try reloading.'}
        {status === 'too-large' && 'This shared folder is too large to open.'}
        {status === 'ended' && 'This synced share has ended.'}
      </p>
      <ShareBannerActions onDiscard={onDiscard}>
        {canImport && (
          <AlertDialog.Root>
            <AlertDialog.Trigger asChild>
              <TooltipButton
                type="button"
                className="preview-export-btn"
                aria-label="Import a copy"
                tooltip="Import a copy"
                disabled={importDisabled}
              >
                <CopyIcon aria-hidden="true" />
                <span className="shared-preview-desktop-label">
                  Import a copy
                </span>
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
                    This saves an editable copy to your files. Your copy won’t
                    receive updates from the owner.
                  </AlertDialog.Description>
                </div>
                <div className="file-dialog-footer">
                  <AlertDialog.Cancel className="file-dialog-button">
                    Keep viewing
                  </AlertDialog.Cancel>
                  <AlertDialog.Action
                    className="file-dialog-button file-dialog-button--primary"
                    disabled={importDisabled}
                    onClick={onImport}
                  >
                    Import copy
                  </AlertDialog.Action>
                </div>
              </AlertDialog.Content>
            </AlertDialog.Portal>
          </AlertDialog.Root>
        )}
      </ShareBannerActions>
    </div>
  )
}
