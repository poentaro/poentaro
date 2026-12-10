import '../shared-preview-banner.css'
import { ShareBannerActions } from './ShareBannerActions'
import { TooltipButton } from './ToolbarTooltip'

interface SharedPreviewBannerProps {
  isFolder?: boolean
  filename?: string
  /** True while the viewer's own files are still loading: importing then
   * would not see their names and could clash with them. */
  importDisabled: boolean
  onImport: () => void
  onDiscard: () => void
}

export function SharedPreviewBanner({
  isFolder,
  filename,
  importDisabled,
  onImport,
  onDiscard,
}: SharedPreviewBannerProps) {
  const importLabel = isFolder ? 'Import this folder' : 'Import this score'
  return (
    <div className="shared-preview-banner">
      {!isFolder && (
        <p className="shared-preview-mobile-label" title={filename}>
          <strong>{filename}</strong>
        </p>
      )}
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
