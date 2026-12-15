import * as Checkbox from '@radix-ui/react-checkbox'
import * as Dialog from '@radix-ui/react-dialog'
import { CheckIcon, DotFilledIcon } from '@radix-ui/react-icons'
import { useId } from 'react'
import type {
  PartDeclaration,
  PitchInputPreview,
  PitchStep,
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
  stopAtSelectionEnd: boolean
  onStopAtSelectionEndChange: (enabled: boolean) => void
  preview: PitchInputPreview | undefined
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
  stopAtSelectionEnd,
  onStopAtSelectionEndChange,
  preview,
  pitchTarget,
  disabled,
  onStart,
}: ScoreInputSetupProps) {
  const stopAtSelectionEndId = useId()
  return (
    <>
      <div className="score-input-options">
        <ScoreInputPartPicker
          parts={parts}
          value={part}
          onChange={onPartChange}
        />
        {rhythm && (
          <>
            <MetronomeToggleButton
              enabled={metronome}
              disabled={false}
              onChange={onMetronomeChange}
            />
            <label
              className="score-input-checkbox-label"
              htmlFor={stopAtSelectionEndId}
            >
              <Checkbox.Root
                id={stopAtSelectionEndId}
                className="score-input-checkbox"
                checked={stopAtSelectionEnd}
                onCheckedChange={(checked) =>
                  onStopAtSelectionEndChange(checked === true)
                }
              >
                <Checkbox.Indicator>
                  <CheckIcon />
                </Checkbox.Indicator>
              </Checkbox.Root>
              Stop at selection end
            </label>
          </>
        )}
      </div>
      {preview && (
        <PitchTakePreview
          preview={preview}
          current={pitchTarget}
          label={rhythm ? 'Written rhythm' : 'Pitch preview'}
        />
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
