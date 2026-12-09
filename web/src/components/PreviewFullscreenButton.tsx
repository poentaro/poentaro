import { EnterFullScreenIcon, ExitFullScreenIcon } from '@radix-ui/react-icons'
import { TooltipButton } from './ToolbarTooltip'

interface PreviewFullscreenButtonProps {
  fullscreen: boolean
  onToggle: () => void
}

export function PreviewFullscreenButton({
  fullscreen,
  onToggle,
}: PreviewFullscreenButtonProps) {
  const Icon = fullscreen ? ExitFullScreenIcon : EnterFullScreenIcon
  return (
    <TooltipButton
      type="button"
      className="preview-export-btn notation-toggle-trigger"
      aria-label="Fullscreen preview"
      aria-pressed={fullscreen}
      tooltip={
        fullscreen ? 'Exit fullscreen preview' : 'Enter fullscreen preview'
      }
      onClick={onToggle}
    >
      <Icon aria-hidden="true" />
    </TooltipButton>
  )
}
