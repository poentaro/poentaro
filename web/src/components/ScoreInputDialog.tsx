import * as Dialog from '@radix-ui/react-dialog'
import { DotFilledIcon, ResetIcon } from '@radix-ui/react-icons'
import { useEffect, useMemo, useRef, useState } from 'react'
import { useRhythmTapSound } from '../hooks/useRhythmTapSound'
import type { PartDeclaration, ReentryPitch, RhythmGrid } from '../poentaroWasm'
import { poentaroWasm } from '../poentaroWasm'
import type { EditorSelection, MeasureSelection, NoteSpan } from '../types'
import {
  type PitchStep,
  pitchInputSteps,
  pitchKeys,
  type RhythmInputTake,
  shiftPitchSteps,
} from '../utils/scorePitchInput'
import { ensureWasmInit } from '../wasmInit'
import { MetronomeToggleButton } from './MetronomeToggleButton'
import { PitchKeyboardLegend } from './PitchKeyboardLegend'
import { ResponsiveMenuContainerContext } from './ResponsiveMenu'
import { RhythmTakePreview } from './RhythmTakePreview'
import { RhythmTakeReview } from './RhythmTakeReview'
import { ScoreInputPartPicker } from './ScoreInputPartPicker'
import './ScoreInputDialog.css'

export interface ScoreInputSelection {
  mode: 'rhythm' | 'pitch'
  range: MeasureSelection | null
  note: NoteSpan | undefined
}

interface ScoreInputDialogProps {
  selection: ScoreInputSelection
  editorPane: HTMLElement | null
  source: string
  partDeclarations: PartDeclaration[]
  audio: HTMLAudioElement | null
  countIn: number
  generating: boolean
  onPlay: (
    start: number,
    end: number,
    metronome: boolean,
    countIn: boolean,
  ) => void
  onStop: () => void
  metronome: boolean
  onMetronomeChange: (enabled: boolean) => void
  onClose: () => void
  rhythmTake: RhythmInputTake | undefined
  onApply: (
    source: string,
    selection: EditorSelection[],
    take?: RhythmInputTake,
  ) => void
}

export function ScoreInputDialog({
  selection,
  editorPane,
  source,
  partDeclarations,
  audio,
  countIn,
  generating,
  onPlay,
  onStop,
  metronome,
  onMetronomeChange,
  onClose,
  onApply,
  rhythmTake,
}: ScoreInputDialogProps) {
  const { mode, note, range } = selection
  const rhythm = mode === 'rhythm'
  const pane = rhythm ? editorPane : null
  const title = rhythm ? 'Record Rhythm' : 'Re-enter Pitches'
  const parts = partDeclarations.filter(
    ({ settings }) => settings.mode.tag === 'notes',
  )
  const [part, setPart] = useState(
    parts.find(({ abbreviation }) => abbreviation === note?.partAbbreviation)
      ?.abbreviation ??
      parts[0]?.abbreviation ??
      '',
  )
  const [phase, setPhase] = useState<'setup' | 'capture' | 'review'>('setup')
  const [ready, setReady] = useState(false)
  const [container, setContainer] = useState<HTMLDivElement | null>(null)
  const [grid, setGrid] = useState<RhythmGrid>('sixteenth')
  const [taps, setTaps] = useState<number[]>([])
  const [draft, setDraft] = useState(source)
  const [steps, setSteps] = useState<PitchStep[]>([])
  const [cursor, setCursor] = useState(0)
  const [error, setError] = useState('')
  const focusRef = useRef<HTMLButtonElement>(null)
  const heardAudio = useRef(false)
  const tapSound = useRhythmTapSound()
  const current = steps[cursor]

  useEffect(() => {
    void ensureWasmInit().then(
      () => setReady(true),
      () => setError('Unable to load score editing.'),
    )
  }, [])

  useEffect(() => {
    if (phase === 'capture') focusRef.current?.focus()
  }, [phase])

  useEffect(() => {
    if (!rhythm || phase !== 'capture') return
    if (audio) {
      heardAudio.current = true
      return
    }
    if (heardAudio.current) setPhase('review')
    else if (!generating) {
      setError('Playback could not start.')
      setPhase('setup')
    }
  }, [audio, generating, phase, rhythm])

  const close = () => {
    if (rhythm && phase === 'capture') onStop()
    onClose()
  }

  const start = () => {
    if (rhythm && range) {
      setTaps([])
      heardAudio.current = false
      tapSound.prepare()
      onPlay(range.start, range.end, metronome, true)
      focusRef.current?.focus()
    } else if (note) {
      const allSteps = pitchInputSteps(source, part, note, rhythmTake)
      if (allSteps.length === 0) {
        setError('The chosen part has no events from this position onward.')
        return
      }
      setSteps(allSteps)
    }
    setError('')
    setPhase('capture')
  }

  const firstMeasure = range?.start
  const lastMeasure = range?.end
  const take = useMemo(() => {
    if (
      !rhythm ||
      phase === 'setup' ||
      firstMeasure === undefined ||
      lastMeasure === undefined ||
      taps.length === 0
    )
      return
    return poentaroWasm().applyRecordedRhythm(source, {
      part,
      firstMeasure,
      lastMeasure,
      onsetsSeconds: Float64Array.from(taps),
      grid,
    })
  }, [rhythm, phase, firstMeasure, lastMeasure, taps, source, part, grid])

  const pitch = (value?: ReentryPitch) => {
    if (!current) return
    if (value) {
      const result = poentaroWasm().reenterPitch(
        draft,
        part,
        current.ranges,
        value,
        current.tieFragments,
      )
      const encoder = new TextEncoder()
      const shift =
        encoder.encode(result.source).length - encoder.encode(draft).length
      if (shift !== 0) setSteps(shiftPitchSteps(steps, cursor, shift))
      setDraft(result.source)
    }
    setCursor(cursor + 1)
  }

  return (
    <Dialog.Root
      open
      modal={!pane}
      onOpenChange={(open) => {
        if (!open) close()
      }}
    >
      <Dialog.Portal container={pane ?? undefined}>
        {pane ? (
          <div
            className="score-input-overlay score-input-overlay--pane"
            aria-hidden="true"
          />
        ) : (
          <Dialog.Overlay className="score-input-overlay" />
        )}
        <Dialog.Content
          className={
            pane
              ? 'score-input-dialog score-input-dialog--pane'
              : 'score-input-dialog'
          }
          ref={setContainer}
          onInteractOutside={
            pane ? (event) => event.preventDefault() : undefined
          }
        >
          <div className="score-input-dialog-scroll">
            <ResponsiveMenuContainerContext.Provider value={container}>
              <Dialog.Title>{title}</Dialog.Title>
              <Dialog.Description>
                {rhythm && range
                  ? range.start === range.end
                    ? `Measure ${range.start + 1}`
                    : `Measures ${range.start + 1}–${range.end + 1}`
                  : 'Replace pitches in order while keeping the written rhythm.'}
              </Dialog.Description>
              {error && <p role="alert">{error}</p>}
              {phase === 'setup' && (
                <>
                  <div className="score-input-options">
                    <ScoreInputPartPicker
                      parts={parts}
                      value={part}
                      onChange={setPart}
                    />
                    {rhythm && (
                      <MetronomeToggleButton
                        enabled={metronome}
                        disabled={false}
                        onChange={onMetronomeChange}
                      />
                    )}
                  </div>
                  <div className="score-input-actions">
                    <Dialog.Close className="preview-export-btn">
                      Cancel
                    </Dialog.Close>
                    <button
                      className="preview-export-btn"
                      type="button"
                      disabled={!part || !ready}
                      onClick={start}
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
              )}
              {phase === 'capture' && (
                <>
                  <button
                    type="button"
                    ref={focusRef}
                    className="preview-export-btn"
                    onKeyDown={(event) => {
                      if (
                        event.repeat ||
                        event.altKey ||
                        event.metaKey ||
                        event.ctrlKey
                      )
                        return
                      if (rhythm && event.code === 'Space') {
                        event.preventDefault()
                        const onset = audio ? audio.currentTime - countIn : -1
                        if (audio && !audio.paused && onset >= 0) {
                          setTaps((previous) => [...previous, onset])
                          tapSound.play()
                        }
                      } else if (!rhythm) {
                        const key = event.key.toLowerCase()
                        if (key === ' ' || Object.hasOwn(pitchKeys, key)) {
                          event.preventDefault()
                          pitch(key === ' ' ? undefined : pitchKeys[key])
                        }
                      }
                    }}
                  >
                    {rhythm ? 'Rhythm capture' : 'Pitch keyboard'}
                  </button>
                  {rhythm ? (
                    <>
                      <p role="status">
                        {generating
                          ? 'Preparing playback…'
                          : `Tap Space after the count-in · ${taps.length} taps`}
                      </p>
                      {take && <RhythmTakePreview documents={take.preview} />}
                      <div className="score-input-options">
                        <button
                          type="button"
                          className="preview-export-btn"
                          onClick={start}
                        >
                          <ResetIcon aria-hidden="true" />
                          Restart recording
                        </button>
                        <button
                          type="button"
                          className="preview-export-btn"
                          onClick={() => {
                            onStop()
                            setPhase('review')
                          }}
                        >
                          Stop
                        </button>
                      </div>
                    </>
                  ) : (
                    <>
                      <p>
                        {current
                          ? `Measure ${current.measureIndex + 1} · Event ${cursor + 1}`
                          : 'End of part'}
                      </p>
                      <PitchKeyboardLegend />
                      <p>Press Space to skip an event.</p>
                      <div className="score-input-actions">
                        <Dialog.Close className="preview-export-btn">
                          Cancel
                        </Dialog.Close>
                        <button
                          type="button"
                          className="preview-export-btn"
                          onClick={() =>
                            onApply(
                              draft,
                              (current?.ranges ?? []).map(
                                ({ startByte, endByte }) => ({
                                  start: startByte,
                                  end: endByte,
                                }),
                              ),
                            )
                          }
                        >
                          Done
                        </button>
                      </div>
                    </>
                  )}
                </>
              )}
              {phase === 'review' && range && (
                <RhythmTakeReview
                  grid={grid}
                  take={take}
                  audio={audio}
                  generating={generating}
                  onPlay={() => onPlay(range.start, range.end, false, false)}
                  onStop={onStop}
                  onRestart={start}
                  onGridChange={setGrid}
                  onApply={(currentTake) => {
                    const first = currentTake.onsets[0]?.fragments[0]
                    if (first) {
                      onApply(
                        currentTake.source,
                        [{ start: first.startByte, end: first.endByte }],
                        {
                          source: currentTake.source,
                          onsets: currentTake.onsets,
                          part,
                        },
                      )
                    }
                  }}
                />
              )}
            </ResponsiveMenuContainerContext.Provider>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
