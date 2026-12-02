import * as Dialog from '@radix-ui/react-dialog'
import { DotFilledIcon } from '@radix-ui/react-icons'
import type { PartDeclaration, PitchInputPreview } from '../poentaroWasm'
import type { PitchStep } from '../utils/scorePitchInput'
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
  pitchPreview: PitchInputPreview | undefined
  pitchTarget: PitchStep | undefined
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
  pitchPreview,
  pitchTarget,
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
      {pitchPreview && (
        <PitchTakePreview preview={pitchPreview} current={pitchTarget} />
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
          {rhythm ? 'Record' : 'Start'}
        </button>
      </div>
    </>
  )
}
