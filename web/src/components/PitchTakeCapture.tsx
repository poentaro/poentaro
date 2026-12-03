import * as Dialog from '@radix-ui/react-dialog'
import type { ComponentProps } from 'react'
import type { EditorSelection, PitchInputPlayback } from '../types'
import { PitchKeyboardLegend } from './PitchKeyboardLegend'
import { PitchTakePlayback } from './PitchTakePlayback'
import { PitchTakePreview } from './PitchTakePreview'
import type { usePitchEntry } from './usePitchEntry'

interface PitchTakeCaptureProps {
  entry: ReturnType<typeof usePitchEntry>
  onResume: () => void
  playback: PitchInputPlayback | undefined
  player: Omit<ComponentProps<typeof PitchTakePlayback>, 'draft'>
  onApply: (draft: string, selection: EditorSelection[]) => void
}

export function PitchTakeCapture({
  entry,
  onResume,
  playback,
  player,
  onApply,
}: PitchTakeCaptureProps) {
  const { current, cursor, draft, preview } = entry
  return (
    <>
      <header className="score-input-header">
        <Dialog.Title>Re-enter Pitches</Dialog.Title>
        <Dialog.Description className="score-input-position">
          {current
            ? `Measure ${current.measureIndex + 1} · Event ${cursor + 1}`
            : 'End of selection'}
        </Dialog.Description>
      </header>
      {preview && (
        <PitchTakePreview
          preview={preview}
          current={current}
          completedTarget={entry.completedTarget}
          playback={playback}
          onSelect={(note) => {
            if (entry.selectNote(note)) {
              if (playback) player.onStop()
              onResume()
            }
          }}
        />
      )}
      <PitchKeyboardLegend
        keyboard={entry.keyboard}
        onPreview={entry.previewPitch}
        onResume={onResume}
      />
      <footer className="score-input-footer">
        <ul className="score-input-shortcuts" aria-label="Pitch shortcuts">
          <li>
            <kbd aria-label="Left arrow">←</kbd>
            <kbd aria-label="Right arrow">→</kbd> Move
          </li>
          <li>
            <kbd>0</kbd> Rest
          </li>
          <li>
            <kbd>Space</kbd> Skip
          </li>
          <li>
            <kbd>Backspace</kbd> Undo
          </li>
        </ul>
        <div className="score-input-actions">
          <PitchTakePlayback {...player} draft={draft} />
          <Dialog.Close className="preview-export-btn">Cancel</Dialog.Close>
          <button
            type="button"
            className="preview-export-btn"
            onClick={() =>
              onApply(
                draft,
                (current?.ranges ?? []).map(({ startByte, endByte }) => ({
                  start: startByte,
                  end: endByte,
                })),
              )
            }
          >
            Done
          </button>
        </div>
      </footer>
    </>
  )
}
