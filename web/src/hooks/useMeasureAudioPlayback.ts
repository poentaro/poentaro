import type { RefObject } from 'react'
import { useCallback, useRef, useState } from 'react'
import type { NoteTiming, SequenceEntryRange } from '../poentaroWasm'
import type {
  MeasureSelection,
  PitchInputPlayback,
  PlayScoreInputRange,
} from '../types'
import type { NoteCell } from '../utils/noteSpanSelection'
import type { WorkerRequest } from '../worker/poentaro.worker'
import type { PreviewSelectionPlayback } from './useMeasureRangeSelection'
import { useOccurrencePlayback } from './useOccurrencePlayback'
import type { SelectedSequenceRange } from './useSequenceNavigation'

export type MeasurePlaybackMode = 'selection' | 'sequence' | 'all'

interface UseMeasureAudioPlaybackParams {
  workerRef: RefObject<Worker | null>
  sourceRef: RefObject<string>
  enabledTracksRef: RefObject<string[] | undefined>
  renderedTracksRef: RefObject<string[] | undefined>
  selectedMeasureRange: MeasureSelection | null
  /**
   * Read at click time rather than depended on directly, since the selection
   * is owned by `useSequenceNavigation` in `App.tsx`, downstream of this hook
   * (which is itself owned by `usePoentaroWorker`) — a ref avoids the circular
   * dependency of threading a fresh value back into this hook's own call.
   */
  selectedSequenceRangeRef: RefObject<SelectedSequenceRange | null>
  /** The parts and occurrences the latest preview selection plays. Read at
   * click time, same reasoning as `selectedSequenceRangeRef` above. */
  previewSelectionPlaybackRef: RefObject<PreviewSelectionPlayback>
  /** Total measures in the score (`measureSpans.length`), used by `playAll`
   * to span from the first measure through the last written one. */
  totalMeasures: number
  /** Number of `sequence` entries (`0` when the score has none), used by
   * `playAll` to play every entry in `sequence` order. */
  sequenceEntryCount: number
}

/** Manages generating and playing back audio for a range of measures (e.g. the currently selected measures). */
export function useMeasureAudioPlayback({
  workerRef,
  sourceRef,
  enabledTracksRef,
  renderedTracksRef,
  selectedMeasureRange,
  selectedSequenceRangeRef,
  previewSelectionPlaybackRef,
  totalMeasures,
  sequenceEntryCount,
}: UseMeasureAudioPlaybackParams) {
  const [measureAudioGenerating, setMeasureAudioGenerating] = useState(false)
  const [measurePlaybackMode, setMeasurePlaybackMode] =
    useState<MeasurePlaybackMode | null>(null)
  const requestedPlaybackModeRef = useRef<MeasurePlaybackMode>('selection')
  const [measureAudioNoteTimings, setMeasureAudioNoteTimings] = useState<
    NoteTiming[]
  >([])
  const [measureAudioElement, setMeasureAudioElement] =
    useState<HTMLAudioElement | null>(null)
  const [pitchInputPlayback, setPitchInputPlayback] =
    useState<PitchInputPlayback>()
  const [measureAudioCountIn, setMeasureAudioCountIn] = useState(0)
  const currentMeasureAudioRef = useRef<HTMLAudioElement | null>(null)
  const measureAudioRequestIdRef = useRef(0)
  const latestMeasureAudioIdRef = useRef(0)
  const playingDraftRef = useRef(false)
  const measureWavUrlRef = useRef<string | null>(null)
  const [metronomeEnabled, setMetronomeEnabled] = useState(false)
  const metronomeEnabledRef = useRef(metronomeEnabled)
  metronomeEnabledRef.current = metronomeEnabled

  const setNextMeasureWavUrl = useCallback(
    (
      next: string | null,
      nextNoteTimings: NoteTiming[] = [],
      countInSeconds = 0,
    ) => {
      if (currentMeasureAudioRef.current) {
        currentMeasureAudioRef.current.pause()
        currentMeasureAudioRef.current = null
      }
      if (measureWavUrlRef.current) {
        URL.revokeObjectURL(measureWavUrlRef.current)
      }
      measureWavUrlRef.current = next
      setMeasureAudioNoteTimings(playingDraftRef.current ? [] : nextNoteTimings)
      setMeasureAudioCountIn(countInSeconds)
      setPitchInputPlayback(undefined)
      setMeasurePlaybackMode(null)
      if (next) {
        const mode = requestedPlaybackModeRef.current
        const audio = new Audio(next)
        currentMeasureAudioRef.current = audio
        setMeasureAudioElement(audio)
        if (playingDraftRef.current)
          setPitchInputPlayback({ audio, timings: nextNoteTimings })
        const finish = () => {
          if (currentMeasureAudioRef.current !== audio) return
          currentMeasureAudioRef.current = null
          setMeasureAudioElement(null)
          setPitchInputPlayback(undefined)
          setMeasurePlaybackMode(null)
        }
        audio.addEventListener('play', () => {
          if (currentMeasureAudioRef.current === audio)
            setMeasurePlaybackMode(mode)
        })
        audio.addEventListener('ended', finish)
        audio.addEventListener('pause', () => {
          if (currentMeasureAudioRef.current === audio)
            setMeasurePlaybackMode(null)
        })
        audio.play().catch(finish)
      } else {
        setMeasureAudioElement(null)
      }
    },
    [],
  )

  const stopMeasurePlayback = useCallback(() => {
    latestMeasureAudioIdRef.current = ++measureAudioRequestIdRef.current
    setMeasureAudioGenerating(false)
    setPitchInputPlayback(undefined)
    if (currentMeasureAudioRef.current) {
      currentMeasureAudioRef.current.pause()
      currentMeasureAudioRef.current = null
    }
    setMeasureAudioElement(null)
    setMeasurePlaybackMode(null)
  }, [])

  // biome-ignore lint/correctness/useExhaustiveDependencies: workerRef/sourceRef/enabledTracksRef are stable refs passed in as params
  const playMeasureRange = useCallback(
    (
      mode: MeasurePlaybackMode,
      startMeasureIndex: number,
      endMeasureIndex: number,
      extendToLastOccurrence: boolean,
      respectSequence: boolean,
      sequenceEntries?: SequenceEntryRange[],
      /** When given, overrides the normally-enabled tracks (mute/solo state)
       * for just this playback — e.g. "play selection" muting every part
       * outside the range-selected notes. */
      enabledTracksOverride?: string[] | null,
      /** When given, narrows the generated clip down to exactly these
       * range-selected notes' elapsed-seconds span — sample-accurately
       * trimmed and fade-cut in Rust (see `crate::wav::TrimWindow`) rather
       * than playing the whole `[startMeasureIndex, endMeasureIndex]`
       * range. Only "play selection" (`playNoteSelection`) passes this. */
      trimToSelectedNoteCells?: NoteCell[],
      countIn = false,
      metronome = metronomeEnabledRef.current,
      draft?: Parameters<PlayScoreInputRange>[4],
    ) => {
      const worker = workerRef.current
      if (!worker) return
      const id = ++measureAudioRequestIdRef.current
      latestMeasureAudioIdRef.current = id
      requestedPlaybackModeRef.current = mode
      setMeasureAudioGenerating(true)
      playingDraftRef.current = draft !== undefined
      worker.postMessage({
        type: 'generateMeasureRangeAudio',
        source: draft?.source ?? sourceRef.current,
        pitchInputPart: draft?.part,
        id,
        startMeasureIndex,
        endMeasureIndex,
        extendToLastOccurrence,
        respectSequence,
        sequenceEntries,
        enabledTracks:
          enabledTracksOverride === null
            ? undefined
            : (enabledTracksOverride ?? enabledTracksRef.current),
        clicks: { metronome, countIn },
        // Always the part-visibility toggle's own state (never the
        // selection override above) — see `visibleTracks`'s doc comment in
        // `worker/messages.ts`.
        visibleTracks: renderedTracksRef.current,
        trimToSelectedNoteCells,
      } satisfies WorkerRequest)
    },
    [],
  )

  // A selected `sequence` entry plays as that occurrence, with its
  // `WITH`/`WITHOUT`/`ONLY` (e.g. the second `A WITH [i] 2` sings line 2),
  // for as long as the selection is still the entry's measures. Returns
  // whether it played.
  // biome-ignore lint/correctness/useExhaustiveDependencies: selectedSequenceRangeRef is a stable ref read at call time, not a reactive dependency
  const playSelectedSequenceEntry = useCallback(
    (selected: { start: number; end: number }) => {
      const entry = selectedSequenceRangeRef.current
      if (
        entry === null ||
        entry.coveredMeasures.start !== selected.start ||
        entry.coveredMeasures.end !== selected.end
      )
        return false
      playMeasureRange(
        'selection',
        entry.start,
        entry.end,
        false,
        true,
        entry.entryRanges,
      )
      return true
    },
    [playMeasureRange],
  )

  const playSelectedOccurrence = useOccurrencePlayback(
    playMeasureRange,
    previewSelectionPlaybackRef,
  )

  // biome-ignore lint/correctness/useExhaustiveDependencies: previewSelectionPlaybackRef is a stable ref read at call time, not a reactive dependency
  const playSelectedMeasures = useCallback(() => {
    if (selectedMeasureRange === null) return
    if (
      selectedMeasureRange.sequenceSelection &&
      playSelectedSequenceEntry(selectedMeasureRange)
    )
      return
    const { partNames } = previewSelectionPlaybackRef.current
    if (playSelectedOccurrence(partNames)) return
    // Exact range: stop at the end measure's first occurrence, so a
    // single-measure selection (e.g. "play current measure") doesn't
    // overrun into a later D.C./D.S. al Coda repeat pass. Ignore
    // sequence/D.C./D.S. entirely, so "play current measure" always plays
    // exactly what is written, regardless of any part omission a sequence
    // entry might apply to this measure's occurrence(s).
    //
    // `enabledTracksOverride` mutes every part outside a no-mounted-editor
    // (Synced/shared viewer) part-label/measure/bar-line selection, the same
    // way the editor's "play selection" mutes every part outside a note
    // range-select (see `playNoteSelection` below) — without switching this
    // button over to that "Selection" flow, since a viewer's selection never
    // flips `notePlaybackSelectionActive` (see
    // `measureRangeSelectedPartNames`'s doc comment in
    // `useMeasureRangeSelection.ts`).
    playMeasureRange(
      'selection',
      selectedMeasureRange.start,
      selectedMeasureRange.end,
      false,
      false,
      undefined,
      partNames,
    )
  }, [
    selectedMeasureRange,
    playMeasureRange,
    playSelectedSequenceEntry,
    playSelectedOccurrence,
  ])

  // biome-ignore lint/correctness/useExhaustiveDependencies: selectedSequenceRangeRef is a stable ref read at call time, not a reactive dependency
  const playFromCurrentMeasure = useCallback(() => {
    const range = selectedSequenceRangeRef.current
    if (range === null) return
    // Exact range: play only the selected `sequence` entries, stopping at
    // the end of the last one. No D.C./D.S./sequence continuation past it.
    // `respectSequence: true` so any `(-abbrev ...)` part omission on the
    // selected entry/entries is honored, not just the written score.
    // The entry index range (rather than just the written measure range)
    // disambiguates a repeated label (e.g. `A, B(-x), B`): every occurrence
    // shares the same written measure range, so without it the backend
    // always resolves to the first occurrence regardless of which one was
    // actually selected.
    playMeasureRange(
      'sequence',
      range.start,
      range.end,
      false,
      true,
      range.entryRanges,
    )
  }, [playMeasureRange])

  // Plays the whole score — the same performance `generateFullAudio`
  // (Export WAV) renders, but through this hook's autoplay + cursor-sync
  // channel instead of a static downloadable player. With a `sequence`,
  // every entry is passed as an explicit entry range: resolving the written
  // first/last measures by occurrence instead would clip (or fall back to
  // written order) whenever the sequence doesn't start at the first written
  // measure or end at the last one (e.g. `B, A`).
  const playAll = useCallback(() => {
    if (totalMeasures === 0) return
    playMeasureRange(
      'all',
      0,
      totalMeasures - 1,
      true,
      true,
      sequenceEntryCount > 0
        ? [{ start: 0, end: sequenceEntryCount - 1 }]
        : undefined,
      undefined,
      undefined,
      true,
    )
  }, [playMeasureRange, totalMeasures, sequenceEntryCount])

  // Plays only the range-selected parts (see `useNoteSelection`), muting
  // every other part, then trims the generated clip down to exactly the
  // selected notes' elapsed-seconds span (sample-accurate trim/fade done in
  // Rust — see `crate::wav::TrimWindow`) instead of playing the selection's
  // full boundary measures.
  const playNoteSelection = useCallback(
    (
      minMeasureIndex: number,
      maxMeasureIndex: number,
      selectedPartNames: string[],
      selectedCells: NoteCell[],
    ) => {
      if (playSelectedOccurrence(selectedPartNames, selectedCells)) return
      if (
        playSelectedSequenceEntry({
          start: minMeasureIndex,
          end: maxMeasureIndex,
        })
      )
        return
      playMeasureRange(
        'selection',
        minMeasureIndex,
        maxMeasureIndex,
        false,
        false,
        undefined,
        selectedPartNames,
        selectedCells,
      )
    },
    [playMeasureRange, playSelectedSequenceEntry, playSelectedOccurrence],
  )

  const playScoreInputRange = useCallback<PlayScoreInputRange>(
    (start, end, metronome, countIn, draft) => {
      stopMeasurePlayback()
      const visible = renderedTracksRef.current
      const tracks =
        draft?.part && visible
          ? [...new Set([...visible, draft.part])]
          : visible
      playMeasureRange(
        'selection',
        start,
        end ?? totalMeasures - 1,
        false,
        false,
        undefined,
        tracks ?? null,
        undefined,
        countIn,
        metronome,
        draft,
      )
    },
    [playMeasureRange, renderedTracksRef, stopMeasurePlayback, totalMeasures],
  )

  return {
    playScoreInputRange,
    measureAudioCountIn,
    measureAudioGenerating,
    setMeasureAudioGenerating,
    measurePlaybackMode,
    measureAudioNoteTimings,
    pitchInputPlayback,
    measureAudioElement,
    setNextMeasureWavUrl,
    stopMeasurePlayback,
    playSelectedMeasures,
    playFromCurrentMeasure,
    playNoteSelection,
    playAll,
    metronomeEnabled,
    setMetronomeEnabled,
    latestMeasureAudioIdRef,
    measureWavUrlRef,
  }
}
