import * as Dialog from '@radix-ui/react-dialog'
import { PlayIcon, StopIcon } from '@radix-ui/react-icons'
import { useState } from 'react'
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
  onGridChange: (value: RhythmGrid) => void
  onApply: (take: RhythmTake) => void
}

export function RhythmTakeReview({
  grid,
  take,
  onGridChange,
  onApply,
}: RhythmTakeReviewProps) {
  const [playing, setPlaying] = useState(false)
  const sound = useRhythmTapSound()
  const stop = () => {
    sound.stopTake()
    setPlaying(false)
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
          onClick={() => {
            if (playing) stop()
            else if (
              take &&
              sound.playTake(take.playback, () => setPlaying(false))
            ) {
              setPlaying(true)
            }
          }}
        >
          {playing ? (
            <StopIcon aria-hidden="true" />
          ) : (
            <PlayIcon aria-hidden="true" />
          )}
          {playing ? 'Stop rhythm' : 'Play rhythm'}
        </button>
      </div>
      {take ? (
        <RhythmTakePreview documents={take.preview} />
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
      </div>
    </>
  )
}
