import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'
import { TooltipButton } from './ToolbarTooltip'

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
  const importLabel = folderName ? 'Import this folder' : 'Import this score'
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
      <ShareBannerActions onDiscard={onDiscard}>
        <TooltipButton
          type="button"
          className="shared-preview-import-btn"
          aria-label={importLabel}
          tooltip={importLabel}
          disabled={importDisabled}
          onClick={onImport}
        >
          <span className="shared-preview-desktop-label">{importLabel}</span>
          <span className="shared-preview-mobile-label">Import</span>
        </TooltipButton>
      </ShareBannerActions>
    </div>
  )
}
