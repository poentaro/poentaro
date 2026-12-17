import * as Dialog from '@radix-ui/react-dialog'
import * as Progress from '@radix-ui/react-progress'
import type { VideoExport } from '../hooks/useVideoExport'
import type { VideoShape } from '../poentaroWasm'
import type { VideoProgress, VideoStage } from '../video/videoProgress'
import { VideoShapeThumbnail } from './VideoShapeThumbnail'
import './FileDialogs.css'
import './VideoExportDialog.css'

const SHAPE_LABELS: Record<VideoShape, string> = {
  portrait: 'Portrait 9:16',
  landscape: 'Landscape 16:9',
}

const STAGE_LABELS: Record<VideoStage, string> = {
  singing: 'Singing the lyrics…',
  sound: 'Preparing the score and sound…',
  frames: 'Making the video…',
  finishing: 'Finishing…',
}

function ShapeButton({
  shape,
  onChoose,
}: {
  shape: VideoShape
  onChoose: (shape: VideoShape) => void
}) {
  return (
    <button
      type="button"
      className="video-export-shape"
      onClick={() => onChoose(shape)}
    >
      <VideoShapeThumbnail shape={shape} />
      {SHAPE_LABELS[shape]}
    </button>
  )
}

/** `m:ss`, as the video player shows it. */
function formatClock(seconds: number): string {
  const whole = Math.floor(seconds)
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`
}

/** Only the frames can be counted, so the other stages show no percentage. */
function ExportProgress({ progress }: { progress: VideoProgress }) {
  const percent =
    progress.stage === 'frames'
      ? Math.floor((progress.madeS / progress.totalS) * 100)
      : null
  return (
    <>
      <div className="video-export-status">
        <span role="status">{STAGE_LABELS[progress.stage]}</span>
        {progress.stage === 'frames' && (
          <span>
            {formatClock(progress.madeS)} / {formatClock(progress.totalS)} ·{' '}
            {percent}%
          </span>
        )}
      </div>
      <Progress.Root
        className="video-export-progress"
        aria-label="Video export"
        value={percent}
      >
        <Progress.Indicator
          className="video-export-progress-indicator"
          style={percent === null ? undefined : { width: `${percent}%` }}
        />
      </Progress.Root>
    </>
  )
}

/** Makes the score's play-along video, then plays it and offers it for
 * download. */
export function VideoExportDialog({
  videoExport: { status, start, close },
}: {
  videoExport: VideoExport
}) {
  return (
    <Dialog.Root
      open={status.type !== 'closed'}
      onOpenChange={(open) => {
        if (!open) close()
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay className="file-dialog-overlay" />
        <Dialog.Content
          className="file-dialog"
          aria-describedby={undefined}
          // A stray click would throw away a long export.
          onInteractOutside={(event) => event.preventDefault()}
        >
          <div className="file-dialog-header">
            <Dialog.Title className="file-dialog-title">Video</Dialog.Title>
            <Dialog.Close className="file-dialog-close" aria-label="Close">
              ×
            </Dialog.Close>
          </div>
          <div className="file-dialog-body">
            {status.type === 'choosing' && (
              <div className="video-export-shapes">
                <ShapeButton shape="portrait" onChoose={start} />
                <ShapeButton shape="landscape" onChoose={start} />
              </div>
            )}
            {status.type === 'exporting' && (
              <ExportProgress progress={status.progress} />
            )}
            {status.type === 'done' && (
              // biome-ignore lint/a11y/useMediaCaption: the sung words are part of the picture
              <video
                className="video-export-result"
                src={status.url}
                width={status.width}
                height={status.height}
                controls
                playsInline
              />
            )}
            {status.type === 'failed' && (
              <p className="file-dialog-warn" role="alert">
                {status.message}
              </p>
            )}
          </div>
          <div className="file-dialog-footer">
            {status.type === 'done' ? (
              <a
                className="file-dialog-button file-dialog-button--primary video-export-download"
                href={status.url}
                download={status.filename}
              >
                Download
              </a>
            ) : (
              <Dialog.Close className="file-dialog-button">Cancel</Dialog.Close>
            )}
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
