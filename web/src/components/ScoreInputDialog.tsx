import * as Dialog from '@radix-ui/react-dialog'
import { ResetIcon } from '@radix-ui/react-icons'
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
import { PitchTakeCapture } from './PitchTakeCapture'
import { PitchTakePreview } from './PitchTakePreview'
import { ResponsiveMenuContainerContext } from './ResponsiveMenu'
import { RhythmTakePreview } from './RhythmTakePreview'
import { RhythmTakeReview } from './RhythmTakeReview'
import {
  ScoreInputCancelConfirm,
  useScoreInputCancel,
} from './ScoreInputCancelConfirm'
import { ScoreInputSetup } from './ScoreInputSetup'
import { usePitchEntry } from './usePitchEntry'
import './ScoreInputDialog.css'

export interface ScoreInputSelection {
  mode: 'rhythm' | 'pitch'
  range: MeasureSelection | null
  note: NoteSpan | undefined
  enterPitches?: boolean
}

const FIRST_BEAT_EARLY_TAP_SECONDS = 0.05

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
  ) => string | undefined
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
  const [stopAtSelectionEnd, setStopAtSelectionEnd] = useState(true)
  const [grid, setGrid] = useState<RhythmGrid>('sixteenth')
  const [taps, setTaps] = useState<number[]>([])
  const [error, setError] = useState('')
  const apply: typeof onApply = (...args) => {
    const failure = onApply(...args)
    if (failure) setError(failure)
    return failure
  }
  const cancel = useScoreInputCancel()
  const heardAudio = useRef(false)
  const tapSound = useRhythmTapSound()
  const pitchEntry = usePitchEntry({
    source,
    part,
    range,
    note: rhythm ? undefined : note,
    rhythmTake,
    ready,
    started: phase !== 'setup',
  })
  // The selected part's written measures, until a take replaces them.
  const writtenPreview = pitchEntry.preview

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
    if (phase === 'capture') container?.focus({ preventScroll: true })
  }, [container, phase])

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
      onPlay(
        range.start,
        stopAtSelectionEnd ? range.end : undefined,
        metronome,
        true,
      )
      container?.focus({ preventScroll: true })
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

  const recordTap = () => {
    if (!audio || audio.paused) return
    const onset = audio.currentTime - countIn
    if (onset < -FIRST_BEAT_EARLY_TAP_SECONDS) return
    setTaps((previous) => [...previous, Math.max(0, onset)])
    tapSound.play()
  }

  const take = useMemo(() => {
    if (!rhythm || phase === 'setup' || !range || taps.length === 0) return
    return poentaroWasm().applyRecordedRhythm(source, {
      part,
      firstMeasure: range.start,
      lastMeasure: range.end,
      stopAtSelectionEnd,
      onsetsSeconds: Float64Array.from(taps),
      grid,
    })
  }, [rhythm, phase, range, taps, source, part, grid, stopAtSelectionEnd])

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
              cancel.open ||
              phase !== 'capture' ||
              event.repeat ||
              event.altKey ||
              event.metaKey ||
              event.ctrlKey ||
              (event.key === ' ' && event.target instanceof HTMLButtonElement)
            )
              return
            if (rhythm) {
              if (event.code === 'Space') {
                event.preventDefault()
                recordTap()
              }
              return
            }
            if (pitchEntry.handleKey(event.key.toLowerCase()))
              event.preventDefault()
          }}
          onClick={(event) => {
            if (
              rhythm &&
              phase === 'capture' &&
              !cancel.open &&
              event.target instanceof Element &&
              event.target.closest('figure.score-input-preview')
            ) {
              container?.focus({ preventScroll: true })
              recordTap()
            }
          }}
          onInteractOutside={
            pane ? (event) => event.preventDefault() : undefined
          }
        >
          <div className="score-input-dialog-scroll">
            <ResponsiveMenuContainerContext.Provider value={container}>
              {(rhythm || phase === 'setup') && (
                <header className="score-input-header">
                  <Dialog.Title>{title}</Dialog.Title>
                  <Dialog.Description className="score-input-position">
                    {rhythm && range
                      ? range.start === range.end
                        ? `Measure ${range.start + 1}`
                        : `Measures ${range.start + 1}–${range.end + 1}`
                      : 'Replace pitches in order while keeping the written rhythm.'}
                  </Dialog.Description>
                </header>
              )}
              {error && <p role="alert">{error}</p>}
              {phase === 'setup' && (
                <ScoreInputSetup
                  rhythm={rhythm}
                  parts={parts}
                  part={part}
                  onPartChange={setPart}
                  metronome={metronome}
                  onMetronomeChange={onMetronomeChange}
                  stopAtSelectionEnd={stopAtSelectionEnd}
                  onStopAtSelectionEndChange={setStopAtSelectionEnd}
                  preview={writtenPreview}
                  pitchTarget={pitchEntry.setupTarget}
                  disabled={!part || !ready}
                  onStart={start}
                />
              )}
              {rhythm && phase === 'capture' && (
                <>
                  {take?.preview.length ? (
                    <RhythmTakePreview
                      documents={take.preview}
                      latestOnset={take.latestOnset}
                    />
                  ) : (
                    writtenPreview && (
                      <PitchTakePreview
                        preview={writtenPreview}
                        current={undefined}
                        label="Written rhythm"
                      />
                    )
                  )}
                  <footer className="score-input-footer">
                    <p role="status" className="score-input-position">
                      {generating
                        ? 'Preparing playback…'
                        : `Press Space or tap the score after the count-in · ${taps.length} taps`}
                    </p>
                    <div className="score-input-actions">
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
                  </footer>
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
                  onApply={apply}
                />
              )}
              {phase === 'review' && range && (
                <RhythmTakeReview
                  grid={grid}
                  take={take}
                  audio={audio}
                  generating={generating}
                  onPlay={() =>
                    onPlay(
                      range.start,
                      take?.lastMeasure ?? range.end,
                      false,
                      false,
                    )
                  }
                  onStop={onStop}
                  onRestart={start}
                  onGridChange={setGrid}
                  onApply={(currentTake, enterPitches) => {
                    const first = currentTake.onsets[0]?.fragments[0]
                    if (first) {
                      apply(
                        currentTake.source,
                        [{ start: first.startByte, end: first.endByte }],
                        {
                          source: currentTake.source,
                          onsets: currentTake.onsets,
                          lastMeasure: currentTake.lastMeasure,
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
              phase === 'capture' ? container : cancel.invoker.current
            }
          />
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
