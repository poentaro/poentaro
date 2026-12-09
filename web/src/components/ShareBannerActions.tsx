import { Cross2Icon } from '@radix-ui/react-icons'
import { TooltipButton } from './ToolbarTooltip'

interface ShareBannerActionsProps {
  importLabel?: string
  importDisabled: boolean
  onImport: () => void
  onDiscard: () => void
}

export function ShareBannerActions({
  importLabel,
  importDisabled,
  onImport,
  onDiscard,
}: ShareBannerActionsProps) {
  return (
    <div className="shared-preview-actions">
      {importLabel && (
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
      )}
      <TooltipButton
        type="button"
        className="shared-preview-discard-btn"
        aria-label="Discard"
        tooltip="Discard"
        onClick={onDiscard}
      >
        <span className="shared-preview-desktop-label">Discard</span>
        <Cross2Icon
          className="shared-preview-mobile-label"
          aria-hidden="true"
        />
      </TooltipButton>
    </div>
  )
}
