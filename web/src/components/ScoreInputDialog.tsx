import * as Dialog from '@radix-ui/react-dialog'
import { DotFilledIcon, ResetIcon } from '@radix-ui/react-icons'
import { useEffect, useMemo, useRef, useState } from 'react'
import { useRhythmTapSound } from '../hooks/useRhythmTapSound'
import type { PartDeclaration, RhythmGrid } from '../poentaroWasm'
import { poentaroWasm } from '../poentaroWasm'
import type {
  EditorSelection,
  MeasureSelection,
  NoteSpan,
  PitchInputPlayback,
  PlayScoreInputRange,
} from '../types'
import type { RhythmInputTake } from '../utils/scorePitchInput'
import { ensureWasmInit } from '../wasmInit'
import { MetronomeToggleButton } from './MetronomeToggleButton'
import { PitchTakeCapture } from './PitchTakeCapture'
import { PitchTakePreview } from './PitchTakePreview'
import { ResponsiveMenuContainerContext } from './ResponsiveMenu'
import { RhythmTakePreview } from './RhythmTakePreview'
import { RhythmTakeReview } from './RhythmTakeReview'
import {
  ScoreInputCancelConfirm,
  useScoreInputCancel,
} from './ScoreInputCancelConfirm'
import { ScoreInputPartPicker } from './ScoreInputPartPicker'
import { usePitchEntry } from './usePitchEntry'
import './ScoreInputDialog.css'

export interface ScoreInputSelection {
  mode: 'rhythm' | 'pitch'
  range: MeasureSelection | null
  note: NoteSpan | undefined
  enterPitches?: boolean
}

interface ScoreInputDialogProps {
  selection: ScoreInputSelection
  editorPane: HTMLElement | null
  source: string
  partDeclarations: PartDeclaration[]
  audio: HTMLAudioElement | null
  countIn: number
  generating: boolean
  soundfontReady: boolean
  pitchInputPlayback: PitchInputPlayback | undefined
  onPlay: PlayScoreInputRange
  onStop: () => void
  metronome: boolean
  onMetronomeChange: (enabled: boolean) => void
  onClose: () => void
  rhythmTake: RhythmInputTake | undefined
  onApply: (
    source: string,
    selection: EditorSelection[],
    take?: RhythmInputTake,
    enterPitches?: boolean,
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
  soundfontReady,
  pitchInputPlayback,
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
  const pane = editorPane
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
  const [error, setError] = useState('')
  const cancel = useScoreInputCancel()
  const focusRef = useRef<HTMLButtonElement>(null)
  const heardAudio = useRef(false)
  const tapSound = useRhythmTapSound()
  const pitchEntry = usePitchEntry({
    source,
    part,
    range: rhythm ? null : range,
    note: rhythm ? undefined : note,
    rhythmTake,
    ready,
    started: phase !== 'setup',
  })
  const pitchPreview = pitchEntry.preview

  useEffect(() => {
    void ensureWasmInit().then(
      () => setReady(true),
      () => setError('Unable to load score editing.'),
    )
  }, [])

  const startPitch = pitchEntry.start
  useEffect(() => {
    if (selection.enterPitches && ready && phase === 'setup' && startPitch()) {
      setPhase('capture')
    }
  }, [selection.enterPitches, ready, phase, startPitch])

  useEffect(() => {
    if (phase === 'capture') {
      if (rhythm) focusRef.current?.focus()
      else container?.focus({ preventScroll: true })
    }
  }, [container, phase, rhythm])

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
      if (!pitchEntry.start()) {
        setError(
          'The chosen part has no events from this position in the selection.',
        )
        return
      }
    }
    setError('')
    setPhase('capture')
  }

  const take = useMemo(() => {
    if (!rhythm || phase === 'setup' || !range || taps.length === 0) return
    return poentaroWasm().applyRecordedRhythm(source, {
      part,
      firstMeasure: range.start,
      lastMeasure: range.end,
      onsetsSeconds: Float64Array.from(taps),
      grid,
    })
  }, [rhythm, phase, range, taps, source, part, grid])

  return (
    <Dialog.Root open modal={!pane} onOpenChange={cancel.request}>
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
              ? 'score-input-dialog score-input-dialog--pane score-input-dialog--full-pane'
              : 'score-input-dialog'
          }
          ref={setContainer}
          tabIndex={-1}
          onKeyDown={(event) => {
            if (
              rhythm ||
              cancel.open ||
              phase !== 'capture' ||
              event.repeat ||
              event.altKey ||
              event.metaKey ||
              event.ctrlKey ||
              (event.key === ' ' && event.target instanceof HTMLButtonElement)
            )
              return
            if (pitchEntry.handleKey(event.key.toLowerCase()))
              event.preventDefault()
          }}
          onInteractOutside={
            pane ? (event) => event.preventDefault() : undefined
          }
        >
          <div className="score-input-dialog-scroll">
            <ResponsiveMenuContainerContext.Provider value={container}>
              {(rhythm || phase === 'setup') && (
                <>
                  <Dialog.Title>{title}</Dialog.Title>
                  <Dialog.Description>
                    {rhythm && range
                      ? range.start === range.end
                        ? `Measure ${range.start + 1}`
                        : `Measures ${range.start + 1}–${range.end + 1}`
                      : 'Replace pitches in order while keeping the written rhythm.'}
                  </Dialog.Description>
                </>
              )}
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
                  {!rhythm && pitchPreview && (
                    <PitchTakePreview
                      preview={pitchPreview}
                      current={pitchEntry.setupTarget}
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
              {rhythm && phase === 'capture' && (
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
                      if (event.code === 'Space') {
                        event.preventDefault()
                        const onset = audio ? audio.currentTime - countIn : -1
                        if (audio && !audio.paused && onset >= 0) {
                          setTaps((previous) => [...previous, onset])
                          tapSound.play()
                        }
                      }
                    }}
                  >
                    Rhythm capture
                  </button>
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
              )}
              {!rhythm && phase === 'capture' && (
                <PitchTakeCapture
                  entry={pitchEntry}
                  onResume={() => container?.focus({ preventScroll: true })}
                  playback={pitchInputPlayback}
                  player={{
                    available: soundfontReady,
                    audio,
                    generating,
                    part,
                    range,
                    onPlay,
                    onStop,
                  }}
                  onApply={onApply}
                />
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
                  onApply={(currentTake, enterPitches) => {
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
                        enterPitches,
                      )
                    }
                  }}
                />
              )}
            </ResponsiveMenuContainerContext.Provider>
          </div>
          <ScoreInputCancelConfirm
            open={cancel.open}
            container={container}
            rhythm={rhythm}
            onKeep={cancel.keep}
            onDiscard={close}
            restoreFocus={
              phase !== 'capture'
                ? cancel.invoker.current
                : rhythm
                  ? focusRef.current
                  : container
            }
          />
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
