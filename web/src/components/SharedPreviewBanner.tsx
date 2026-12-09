import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'

interface SharedPreviewBannerProps {
  /** Name of the shared folder, when the link is a static folder link. */
  folderName?: string
  filename?: string
  /** True while the viewer's own files are still loading: importing then
   * would not see their names and could clash with them. */
  importDisabled: boolean
  onImport: () => void
  onDiscard: () => void
}

export function SharedPreviewBanner({
  folderName,
  filename,
  importDisabled,
  onImport,
  onDiscard,
}: SharedPreviewBannerProps) {
  return (
    <div className="shared-preview-banner">
      <p
        className={folderName ? undefined : 'shared-preview-mobile-label'}
        title={folderName ?? filename}
      >
        {folderName && (
          <span className="shared-preview-desktop-label">Shared folder: </span>
        )}
        <strong>{folderName ?? filename}</strong>
      </p>
      <ShareBannerActions
        importLabel={folderName ? 'Import this folder' : 'Import this score'}
        importDisabled={importDisabled}
        onImport={onImport}
        onDiscard={onDiscard}
      />
    </div>
  )
}
