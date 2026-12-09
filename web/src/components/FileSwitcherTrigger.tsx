import { ChevronDownIcon, FileIcon } from '@radix-ui/react-icons'
import { forwardRef } from 'react'
import { displayFileName } from '../fileStore'
import type { FileActiveLabel } from '../poentaroWasm'
import { TooltipButton } from './ToolbarTooltip'

interface FileSwitcherTriggerProps {
  activeLabel: FileActiveLabel
  isLoadingCloud: boolean
}

/** The toolbar button showing the active file (its folders as a muted
 * prefix); it opens the file browser. Forwards its ref and extra props so
 * the dialog trigger can wrap it. */
export const FileSwitcherTrigger = forwardRef<
  HTMLButtonElement,
  FileSwitcherTriggerProps & React.ComponentPropsWithoutRef<'button'>
>(function FileSwitcherTrigger(
  { activeLabel, isLoadingCloud, ...buttonProps },
  ref,
) {
  return (
    <TooltipButton
      {...buttonProps}
      ref={ref}
      type="button"
      className="preview-export-btn file-switcher-trigger"
      tooltip={[
        ...activeLabel.folderNames,
        displayFileName(activeLabel.fileName),
      ].join(' / ')}
    >
      <FileIcon className="file-switcher-compact-icon" aria-hidden="true" />
      <span className="file-switcher-trigger-label">
        {activeLabel.folderNames.length > 0 && (
          <span className="file-switcher-folder-prefix">
            {`${activeLabel.folderNames.join(' / ')} / `}
          </span>
        )}
        <span className="file-switcher-file-name">
          {displayFileName(activeLabel.fileName)}
        </span>
      </span>
      {isLoadingCloud ? (
        <span className="file-tab-bar-spinner" aria-hidden="true" />
      ) : (
        <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
      )}
    </TooltipButton>
  )
})
