import { MetronomeIcon } from './icons/PlaybackIcons'
import { TooltipButton } from './ToolbarTooltip'

interface MetronomeToggleButtonProps {
  className?: string
  enabled: boolean
  disabled: boolean
  onChange: (enabled: boolean) => void
}

export function MetronomeToggleButton({
  className,
  enabled,
  disabled,
  onChange,
}: MetronomeToggleButtonProps) {
  return (
    <TooltipButton
      tooltip="Click on every beat while playing"
      type="button"
      className={`${className ? `${className} ` : ''}metronome-toggle-btn${enabled ? ' metronome-toggle-btn--on' : ''}`}
      data-testid="metronome-toggle"
      aria-pressed={enabled}
      disabled={disabled}
      onClick={() => onChange(!enabled)}
      aria-label={enabled ? 'Metronome on' : 'Metronome off'}
    >
      <MetronomeIcon className="play-btn-icon" />
      <span className="preview-toolbar-label">Tick</span>
    </TooltipButton>
  )
}
