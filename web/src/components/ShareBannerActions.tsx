import { Cross2Icon } from '@radix-ui/react-icons'
import type { ReactNode } from 'react'
import { TooltipButton } from './ToolbarTooltip'

interface ShareBannerActionsProps {
  children?: ReactNode
  onDiscard: () => void
}

export function ShareBannerActions({
  children,
  onDiscard,
}: ShareBannerActionsProps) {
  return (
    <div className="shared-preview-actions">
      {children}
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
