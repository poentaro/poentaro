import * as Dialog from '@radix-ui/react-dialog'
import { DotFilledIcon } from '@radix-ui/react-icons'
import type {
  PartDeclaration,
  PitchInputPreview,
  PitchStep,
  RhythmBlocker,
} from '../poentaroWasm'
import { MetronomeToggleButton } from './MetronomeToggleButton'
import { PitchTakePreview } from './PitchTakePreview'
import { ScoreInputPartPicker } from './ScoreInputPartPicker'

interface ScoreInputSetupProps {
  rhythm: boolean
  parts: PartDeclaration[]
  part: string
  onPartChange: (part: string) => void
  metronome: boolean
  onMetronomeChange: (enabled: boolean) => void
  preview: PitchInputPreview | undefined
  pitchTarget: PitchStep | undefined
  rhythmBlocker: RhythmBlocker | undefined
  disabled: boolean
  onStart: () => void
}

/** The score input dialog's first step: choose the part, then start. */
export function ScoreInputSetup({
  rhythm,
  parts,
  part,
  onPartChange,
  metronome,
  onMetronomeChange,
  preview,
  pitchTarget,
  rhythmBlocker,
  disabled,
  onStart,
}: ScoreInputSetupProps) {
  return (
    <>
      <div className="score-input-options">
        <ScoreInputPartPicker
          parts={parts}
          value={part}
          onChange={onPartChange}
        />
        {rhythm && (
          <MetronomeToggleButton
            enabled={metronome}
            disabled={false}
            onChange={onMetronomeChange}
          />
        )}
      </div>
      {preview && (
        <PitchTakePreview
          preview={preview}
          current={pitchTarget}
          label={rhythm ? 'Written rhythm' : 'Pitch preview'}
        />
      )}
      {rhythmBlocker && (
        <p role="status" className="score-input-position">
          {rhythmBlocker.message}
        </p>
      )}
      <div className="score-input-actions">
        <Dialog.Close className="preview-export-btn">Cancel</Dialog.Close>
        <button
          className="preview-export-btn"
          type="button"
          disabled={disabled}
          onClick={onStart}
        >
          {rhythm && (
            <DotFilledIcon
              className="score-input-record-icon"
              aria-hidden="true"
            />
          )}
          {rhythmBlocker?.canReplaceGroups
            ? 'Record and replace groups'
            : rhythm
              ? 'Record'
              : 'Start'}
        </button>
      </div>
    </>
  )
}
