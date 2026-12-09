import { EnterFullScreenIcon, ExitFullScreenIcon } from '@radix-ui/react-icons'
import { TooltipButton } from './ToolbarTooltip'

interface PreviewFullscreenButtonProps {
  fullscreen: boolean
  onToggle: () => void
}

/** Always on the toolbar, never in a menu. In fullscreen it fills, so the
 * way out is easy to spot; the label hides with the others when compact. */
export function PreviewFullscreenButton({
  fullscreen,
  onToggle,
}: PreviewFullscreenButtonProps) {
  const Icon = fullscreen ? ExitFullScreenIcon : EnterFullScreenIcon
  return (
    <TooltipButton
      type="button"
      className={`preview-export-btn notation-toggle-trigger preview-fullscreen-btn${fullscreen ? ' preview-fullscreen-btn--on' : ''}`}
      aria-label="Fullscreen preview"
      aria-pressed={fullscreen}
      tooltip={
        fullscreen ? 'Exit fullscreen preview' : 'Enter fullscreen preview'
      }
      onClick={onToggle}
    >
      <Icon aria-hidden="true" />
      <span className="preview-toolbar-label">
        {fullscreen ? 'Exit' : 'Fullscreen'}
      </span>
    </TooltipButton>
  )
}
