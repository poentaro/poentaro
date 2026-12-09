import { PauseIcon, PlayIcon } from './icons/PlaybackIcons'
import { TooltipButton } from './ToolbarTooltip'

interface PlayMeasureButtonProps {
  disabled: boolean
  loading: boolean
  playing: boolean
  measureRange: { start: number; end: number } | null
  /** True while a note range-select (see `useNoteSelection`) is active. When
   * set, the button plays only the selected notes instead of the measure(s)
   * under the cursor, and its label/tooltip reflect that. */
  noteSelectionActive: boolean
  onClick: () => void
  onPause: () => void
  shortcutLabel: string
}

function measureLabel(range: { start: number; end: number }): string {
  if (range.start === range.end) {
    return `Measure ${range.start + 1}`
  }
  return `Measures ${range.start + 1}–${range.end + 1}`
}

export function PlayMeasureButton({
  disabled,
  loading,
  playing,
  measureRange,
  noteSelectionActive,
  onClick,
  onPause,
  shortcutLabel,
}: PlayMeasureButtonProps) {
  const label = noteSelectionActive
    ? 'Selection'
    : measureRange !== null
      ? measureLabel(measureRange)
      : null

  const actionLabel = playing
    ? label
      ? `Pause ${label}`
      : 'Pause playback'
    : label
      ? `Play ${label}`
      : 'Play selected measure(s)'
  const Icon = playing ? PauseIcon : PlayIcon

  const tooltip = playing
    ? 'Pause playback'
    : noteSelectionActive
      ? 'Play selected notes'
      : measureRange === null
        ? 'Move cursor into a measure to enable'
        : 'Play selected measure(s)'

  return (
    <TooltipButton
      tooltip={tooltip}
      shortcut={shortcutLabel}
      type="button"
      className={`preview-export-btn notation-toggle-trigger play-measure-btn${playing ? ' play-measure-btn--playing' : ''}`}
      data-testid="play-measure-button"
      disabled={!playing && disabled}
      onClick={playing ? onPause : onClick}
      aria-label={actionLabel}
    >
      {loading && !playing ? (
        <span className="play-measure-spinner" aria-hidden="true" />
      ) : (
        <Icon className="play-btn-icon" />
      )}
      <span className="preview-toolbar-label">{label ?? 'Selection'}</span>
    </TooltipButton>
  )
}
