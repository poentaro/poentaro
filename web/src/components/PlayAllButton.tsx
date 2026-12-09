import { ListVideo } from 'lucide-react'
import { PauseIcon, PlayIcon } from './icons/PlaybackIcons'
import { TooltipButton } from './ToolbarTooltip'

interface PlayAllButtonProps {
  disabled: boolean
  loading: boolean
  playing: boolean
  onClick: () => void
  onPause: () => void
}

export function PlayAllButton({
  disabled,
  loading,
  playing,
  onClick,
  onPause,
}: PlayAllButtonProps) {
  return (
    <TooltipButton
      type="button"
      className={`preview-export-btn notation-toggle-trigger play-all-btn${playing ? ' play-all-btn--playing' : ''}`}
      data-testid="play-all-button"
      disabled={!playing && disabled}
      onClick={playing ? onPause : onClick}
      aria-label={playing ? 'Pause playback' : 'Play entire score'}
      tooltip={
        playing
          ? 'Pause playback'
          : 'Play entire score with a one-measure count-in'
      }
    >
      {playing ? (
        <PauseIcon className="play-btn-icon" />
      ) : loading ? (
        <span className="play-measure-spinner" aria-hidden="true" />
      ) : (
        <>
          <PlayIcon className="play-btn-icon preview-toolbar-desktop-icon" />
          <ListVideo
            className="preview-toolbar-mobile-icon"
            aria-hidden="true"
          />
        </>
      )}
      <span className="preview-toolbar-label">All</span>
    </TooltipButton>
  )
}
