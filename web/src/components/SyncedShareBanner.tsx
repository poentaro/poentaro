import { RefreshCw } from 'lucide-react'
import type { SyncedShareViewerStatus } from '../hooks/useSyncedShareViewer'
import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'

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
      <ShareBannerActions
        importLabel={
          canImport
            ? folderName
              ? 'Import this folder'
              : 'Import to my scores'
            : undefined
        }
        importDisabled={importDisabled}
        onImport={onImport}
        onDiscard={onDiscard}
      />
    </div>
  )
}
