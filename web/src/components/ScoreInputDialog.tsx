import * as Dialog from '@radix-ui/react-dialog'
import { useEffect, useRef, useState } from 'react'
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
import {
  ResponsiveMenu,
  ResponsiveMenuContainerContext,
} from './ResponsiveMenu'
import './ScoreInputDialog.css'

const grids: { value: RhythmGrid; label: string }[] = [
  { value: 'quarter', label: 'Quarter notes (1/4)' },
  { value: 'eighth', label: 'Eighth notes (1/8)' },
  { value: 'sixteenth', label: 'Sixteenth notes (1/16)' },
]

export interface ScoreInputSelection {
  mode: 'rhythm' | 'pitch'
  range: MeasureSelection | null
  note: NoteSpan | undefined
}

interface ScoreInputDialogProps {
  selection: ScoreInputSelection
  source: string
  partDeclarations: PartDeclaration[]
  audio: HTMLAudioElement | null
  countIn: number
  generating: boolean
  onPlay: (start: number, end: number) => void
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
      onPlay(range.start, range.end)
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

  const take =
    rhythm && phase === 'review' && range
      ? poentaroWasm().applyRecordedRhythm(source, {
          part,
          firstMeasure: range.start,
          lastMeasure: range.end,
          onsetsSeconds: Float64Array.from(taps),
          grid,
        })
      : undefined
  const stream = take && poentaroWasm().extractPartStream(take.source, part)
  const preview =
    stream && stream.tag === 'ok' && range
      ? new TextDecoder()
          .decode(
            new TextEncoder()
              .encode(stream.val.text)
              .slice(
                stream.val.measureStarts[range.start],
                stream.val.measureStarts[range.end + 1],
              ),
          )
          .trim()
      : ''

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
      onOpenChange={(open) => {
        if (!open) close()
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay className="score-input-overlay" />
        <Dialog.Content className="score-input-dialog" ref={setContainer}>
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
                  <ResponsiveMenu.Root>
                    <ResponsiveMenu.Trigger asChild>
                      <button type="button" className="preview-export-btn">
                        Part ·{' '}
                        {parts.find(({ abbreviation }) => abbreviation === part)
                          ?.displayName ?? 'No melodic parts'}
                      </button>
                    </ResponsiveMenu.Trigger>
                    <ResponsiveMenu.Content
                      title="Target part"
                      className="export-menu-list"
                    >
                      {parts.map(({ abbreviation, displayName }) => (
                        <ResponsiveMenu.Item
                          key={abbreviation}
                          className="export-menu-item"
                          onSelect={() => setPart(abbreviation)}
                        >
                          {displayName} [{abbreviation}]
                        </ResponsiveMenu.Item>
                      ))}
                    </ResponsiveMenu.Content>
                  </ResponsiveMenu.Root>
                  {rhythm && (
                    <MetronomeToggleButton
                      enabled={metronome}
                      disabled={false}
                      onChange={onMetronomeChange}
                    />
                  )}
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
              {phase === 'review' && (
                <>
                  <ResponsiveMenu.Root>
                    <ResponsiveMenu.Trigger asChild>
                      <button type="button" className="preview-export-btn">
                        Quantize ·{' '}
                        {grids.find(({ value }) => value === grid)?.label}
                      </button>
                    </ResponsiveMenu.Trigger>
                    <ResponsiveMenu.Content
                      title="Quantization grid"
                      className="export-menu-list"
                    >
                      {grids.map(({ value, label }) => (
                        <ResponsiveMenu.Item
                          key={value}
                          className="export-menu-item"
                          onSelect={() => setGrid(value)}
                        >
                          {label}
                        </ResponsiveMenu.Item>
                      ))}
                    </ResponsiveMenu.Content>
                  </ResponsiveMenu.Root>
                  {take ? (
                    <pre>{preview}</pre>
                  ) : (
                    <p>No rhythm to apply at this grid.</p>
                  )}
                  <div className="score-input-actions">
                    <Dialog.Close className="preview-export-btn">
                      Cancel
                    </Dialog.Close>
                    <button
                      type="button"
                      className="preview-export-btn"
                      disabled={!take}
                      onClick={() => {
                        const first = take?.onsets[0]?.fragments[0]
                        if (take && first) {
                          onApply(
                            take.source,
                            [{ start: first.startByte, end: first.endByte }],
                            { ...take, part },
                          )
                        }
                      }}
                    >
                      Apply Rhythm
                    </button>
                  </div>
                </>
              )}
            </ResponsiveMenuContainerContext.Provider>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
