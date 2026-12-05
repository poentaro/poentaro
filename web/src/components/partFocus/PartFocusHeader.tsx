import type { StreamablePart } from '../../poentaroWasm'

interface PartFocusHeaderProps {
  part: StreamablePart
  status: string | undefined
  changedMeasureCount: number
  errorCount: number
  onCancel: () => void
  onApply: (() => void) | undefined
}

export function PartFocusHeader({
  part,
  status,
  changedMeasureCount,
  errorCount,
  onCancel,
  onApply,
}: PartFocusHeaderProps) {
  return (
    <div className="part-focus-header">
      <span className="part-focus-title" data-testid="part-focus-title">
        Editing {part.displayName} [{part.abbreviation}]
      </span>
      <span
        className="part-focus-status"
        data-testid="part-focus-status"
        role="status"
      >
        {status ??
          `${changedMeasureCount} ${changedMeasureCount === 1 ? 'measure' : 'measures'} changed`}
        {errorCount > 0 &&
          ` · ${errorCount} ${errorCount === 1 ? 'error' : 'errors'}`}
      </span>
      <div className="part-focus-actions">
        <button type="button" className="file-dialog-button" onClick={onCancel}>
          Cancel
        </button>
        <button
          type="button"
          className="file-dialog-button file-dialog-button--primary"
          disabled={onApply === undefined}
          onClick={onApply}
        >
          Apply
        </button>
      </div>
    </div>
  )
}
