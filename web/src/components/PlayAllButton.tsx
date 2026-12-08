import { ListVideo } from 'lucide-react'
import { PauseIcon, PlayIcon } from './icons/PlaybackIcons'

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
  if (playing) {
    return (
      <div className="play-measure-wrapper">
        <button
          type="button"
          className="preview-export-btn notation-toggle-trigger play-all-btn play-all-btn--playing"
          data-testid="play-all-button"
          onClick={onPause}
          aria-label="Pause playback"
        >
          <PauseIcon className="play-btn-icon" />
          <span className="preview-toolbar-label">All</span>
        </button>
        <div className="play-measure-tooltip" role="tooltip">
          <span className="play-measure-tooltip-text">Pause playback</span>
        </div>
      </div>
    )
  }

  return (
    <div className="play-measure-wrapper">
      <button
        type="button"
        className="preview-export-btn notation-toggle-trigger play-all-btn"
        data-testid="play-all-button"
        disabled={disabled}
        onClick={onClick}
        aria-label="Play entire score"
      >
        {loading ? (
          <span className="play-measure-spinner" aria-hidden="true" />
        ) : (
          <>
            <PlayIcon className="play-btn-icon preview-toolbar-desktop-icon" />
            <ListVideo
              className="preview-toolbar-mobile-icon"
              aria-hidden="true"
            />
            <span className="preview-toolbar-label">All</span>
          </>
        )}
      </button>
      <div className="play-measure-tooltip" role="tooltip">
        <span className="play-measure-tooltip-text">
          Play entire score with a one-measure count-in
        </span>
      </div>
    </div>
  )
}
