import { ListStart } from 'lucide-react'
import { PauseIcon } from './icons/PlaybackIcons'
import { TooltipButton } from './ToolbarTooltip'

interface PlayFromCurrentMeasureButtonProps {
  disabled: boolean
  loading: boolean
  playing: boolean
  currentMeasure: number | null
  onClick: () => void
  onPause: () => void
  shortcutLabel: string
}

export function PlayFromCurrentMeasureButton({
  disabled,
  loading,
  playing,
  currentMeasure,
  onClick,
  onPause,
  shortcutLabel,
}: PlayFromCurrentMeasureButtonProps) {
  const label = currentMeasure !== null ? `Measure ${currentMeasure + 1}` : null

  const tooltip = playing
    ? 'Pause playback'
    : currentMeasure === null
      ? 'Select a sequence entry to enable'
      : 'Play selected sequence range'
  const Icon = playing ? PauseIcon : ListStart

  return (
    <TooltipButton
      type="button"
      className={`preview-export-btn notation-toggle-trigger play-from-measure-btn${playing ? ' play-from-measure-btn--playing' : ''}`}
      data-testid="play-from-current-measure-button"
      disabled={!playing && disabled}
      onClick={playing ? onPause : onClick}
      aria-label={
        playing
          ? 'Pause playback'
          : label
            ? `Play sequence from ${label}`
            : 'Play selected sequence'
      }
      tooltip={tooltip}
      shortcut={shortcutLabel}
    >
      {loading && !playing ? (
        <span className="play-measure-spinner" aria-hidden="true" />
      ) : (
        <Icon className="play-btn-icon" aria-hidden="true" />
      )}
      <span className="preview-toolbar-label">Sequence</span>
    </TooltipButton>
  )
}
