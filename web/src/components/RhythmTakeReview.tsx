import * as Dialog from '@radix-ui/react-dialog'
import {
  KeyboardIcon,
  PlayIcon,
  ResetIcon,
  StopIcon,
} from '@radix-ui/react-icons'
import { useEffect, useRef, useState } from 'react'
import { useRhythmTapSound } from '../hooks/useRhythmTapSound'
import type { RhythmGrid, RhythmTake } from '../poentaroWasm'
import { ResponsiveMenu } from './ResponsiveMenu'
import { RhythmTakePreview } from './RhythmTakePreview'

const grids: { value: RhythmGrid; label: string }[] = [
  { value: 'quarter', label: 'Quarter notes (1/4)' },
  { value: 'eighth', label: 'Eighth notes (1/8)' },
  { value: 'sixteenth', label: 'Sixteenth notes (1/16)' },
]

interface RhythmTakeReviewProps {
  grid: RhythmGrid
  take: RhythmTake | undefined
  audio: HTMLAudioElement | null
  generating: boolean
  onPlay: () => void
  onStop: () => void
  onRestart: () => void
  onGridChange: (value: RhythmGrid) => void
  onApply: (take: RhythmTake, enterPitches?: boolean) => void
}

export function RhythmTakeReview({
  grid,
  take,
  audio,
  generating,
  onPlay,
  onStop,
  onRestart,
  onGridChange,
  onApply,
}: RhythmTakeReviewProps) {
  const [playing, setPlaying] = useState(false)
  const pending = useRef(false)
  const { prepare, playTake, stopTake } = useRhythmTapSound()
  const playback = take?.playback

  useEffect(() => {
    if (!playing || !playback) return
    if (!audio) {
      if (!generating) {
        pending.current = false
        setPlaying(false)
      }
      return
    }

    const sync = () => playTake(playback, audio.currentTime)
    if (!audio.paused && audio.readyState >= HTMLMediaElement.HAVE_FUTURE_DATA)
      sync()
    audio.addEventListener('playing', sync)
    audio.addEventListener('waiting', stopTake)
    audio.addEventListener('pause', stopTake)
    return () => {
      audio.removeEventListener('playing', sync)
      audio.removeEventListener('waiting', stopTake)
      audio.removeEventListener('pause', stopTake)
      stopTake()
    }
  }, [audio, generating, playback, playing, playTake, stopTake])

  useEffect(
    () => () => {
      if (pending.current) onStop()
    },
    [onStop],
  )

  const stop = () => {
    stopTake()
    if (pending.current) onStop()
    pending.current = false
    setPlaying(false)
  }

  const togglePlayback = () => {
    if (playing) {
      stop()
    } else if (take) {
      prepare()
      pending.current = true
      setPlaying(true)
      onPlay()
    }
  }
  return (
    <>
      <div className="score-input-options">
        <ResponsiveMenu.Root>
          <ResponsiveMenu.Trigger asChild>
            <button type="button" className="preview-export-btn">
              Quantize · {grids.find(({ value }) => value === grid)?.label}
            </button>
          </ResponsiveMenu.Trigger>
          <ResponsiveMenu.Content
            title="Quantization grid"
            className="export-menu-list"
            align="start"
            sideOffset={4}
          >
            {grids.map(({ value, label }) => (
              <ResponsiveMenu.Item
                key={value}
                className="export-menu-item"
                onSelect={() => {
                  stop()
                  onGridChange(value)
                }}
              >
                {label}
              </ResponsiveMenu.Item>
            ))}
          </ResponsiveMenu.Content>
        </ResponsiveMenu.Root>
        <button
          type="button"
          className="preview-export-btn"
          disabled={!take}
          onClick={togglePlayback}
        >
          {playing ? (
            <StopIcon aria-hidden="true" />
          ) : (
            <PlayIcon aria-hidden="true" />
          )}
          {playing ? 'Stop rhythm' : 'Play rhythm'}
        </button>
        <button
          type="button"
          className="preview-export-btn"
          onClick={() => {
            stop()
            onRestart()
          }}
        >
          <ResetIcon aria-hidden="true" />
          Restart recording
        </button>
      </div>
      {take ? (
        <RhythmTakePreview
          documents={take.preview}
          audio={playing ? audio : null}
          timings={take.previewTimings}
        />
      ) : (
        <p>No rhythm to apply at this grid.</p>
      )}
      <div className="score-input-actions">
        <Dialog.Close className="preview-export-btn">Cancel</Dialog.Close>
        <button
          type="button"
          className="preview-export-btn"
          disabled={!take}
          onClick={() => {
            if (take) onApply(take)
          }}
        >
          Apply Rhythm
        </button>
        <button
          type="button"
          className="preview-export-btn"
          disabled={!take}
          onClick={() => {
            if (take) {
              stop()
              onApply(take, true)
            }
          }}
        >
          <KeyboardIcon aria-hidden="true" />
          Apply &amp; Re-enter Pitches
        </button>
      </div>
    </>
  )
}
