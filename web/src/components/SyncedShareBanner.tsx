import { RefreshCw } from 'lucide-react'
import type { SyncedShareViewerStatus } from '../hooks/useSyncedShareViewer'
import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'
import { SyncedShareImportButton } from './SyncedShareImportButton'

interface SyncedShareBannerProps {
  status: SyncedShareViewerStatus
  filename: string | null
  isFolder: boolean
  importDisabled: boolean
  onImport: () => void
  onDiscard: () => void
}

export function SyncedShareBanner({
  status,
  filename,
  isFolder,
  importDisabled,
  onImport,
  onDiscard,
}: SyncedShareBannerProps) {
  return (
    <div className="shared-preview-banner">
      {status === 'synced' && !isFolder && (
        <RefreshCw
          size={16}
          role="img"
          aria-label="Synced score"
          className="shared-preview-mobile-label"
        />
      )}
      {!(status === 'synced' && isFolder) && (
        <p title={filename ?? undefined}>
          {status === 'loading' && 'Loading synced share…'}
          {status === 'synced' && (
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
      )}
      <ShareBannerActions onDiscard={onDiscard}>
        {status === 'synced' && (isFolder || filename) && (
          <SyncedShareImportButton
            item={isFolder ? 'folder' : 'score'}
            disabled={importDisabled}
            onImport={onImport}
          />
        )}
      </ShareBannerActions>
    </div>
  )
}
