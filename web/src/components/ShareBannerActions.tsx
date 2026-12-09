import { Cross2Icon } from '@radix-ui/react-icons'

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
        <button
          type="button"
          className="shared-preview-import-btn"
          aria-label={importLabel}
          title={importLabel}
          disabled={importDisabled}
          onClick={onImport}
        >
          <span className="shared-preview-desktop-label">{importLabel}</span>
          <span className="shared-preview-mobile-label">Import</span>
        </button>
      )}
      <button
        type="button"
        className="shared-preview-discard-btn"
        aria-label="Discard"
        title="Discard"
        onClick={onDiscard}
      >
        <span className="shared-preview-desktop-label">Discard</span>
        <Cross2Icon
          className="shared-preview-mobile-label"
          aria-hidden="true"
        />
      </button>
    </div>
  )
}
