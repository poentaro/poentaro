import { useMemo, useState } from 'react'
import { usePitchTone } from '../hooks/usePitchTone'
import {
  type NoteCellIn,
  type PitchStep,
  poentaroWasm,
  type ReentryPitch,
} from '../poentaroWasm'
import type { MeasureSelection, NoteSpan } from '../types'
import type { RhythmInputTake } from '../utils/scorePitchInput'
import { usePitchKeyboard } from './usePitchKeyboard'

interface PitchEntryOptions {
  source: string
  part: string
  range: MeasureSelection | null
  note: NoteSpan | undefined
  rhythmTake: RhythmInputTake | undefined
  ready: boolean
  started: boolean
}

export function usePitchEntry({
  source,
  part,
  range,
  note,
  rhythmTake,
  ready,
  started,
}: PitchEntryOptions) {
  const keyboard = usePitchKeyboard()
  const playTone = usePitchTone()
  const [draft, setDraft] = useState(source)
  const [steps, setSteps] = useState<PitchStep[]>([])
  const [undoStack, setUndoStack] = useState<
    { draft: string; steps: PitchStep[]; cursor: number }[]
  >([])
  const [cursor, setCursor] = useState(0)
  const current = steps[cursor]
  const pitchStart = range?.start ?? note?.measureIndex
  const pitchEnd = range?.end ?? note?.measureIndex
  const setup = useMemo(
    () =>
      ready &&
      !started &&
      note &&
      pitchStart !== undefined &&
      pitchEnd !== undefined
        ? poentaroWasm().pitchInputSteps(
            source,
            part,
            note,
            rhythmTake && {
              part: rhythmTake.part,
              onsets: rhythmTake.onsets,
            },
            { start: pitchStart, end: pitchEnd },
          )
        : undefined,
    [ready, note, started, source, part, rhythmTake, pitchStart, pitchEnd],
  )
  const pitchPreview = useMemo(() => {
    if (!ready || !part || pitchStart === undefined || pitchEnd === undefined)
      return
    return poentaroWasm().renderPitchInput(draft, part, {
      start: pitchStart,
      end: pitchEnd,
    })
  }, [ready, part, pitchStart, pitchEnd, draft])

  const pitch = (value?: ReentryPitch | 'rest') => {
    if (!current) return
    if (value) {
      const result =
        value === 'rest'
          ? poentaroWasm().reenterRest(draft, part, current.ranges)
          : poentaroWasm().reenterPitch(
              draft,
              part,
              current.ranges,
              value,
              current.tieFragments,
            )
      if (result.source !== draft) {
        setUndoStack((history) => [...history, { draft, steps, cursor }])
        setSteps(poentaroWasm().remapPitchSteps(steps, cursor, result.ranges))
        setDraft(result.source)
      }
    }
    setCursor(cursor + 1)
  }

  const undoPitch = () => {
    const previous = undoStack.at(-1)
    if (!previous) return
    setDraft(previous.draft)
    setSteps(previous.steps)
    setUndoStack(undoStack.slice(0, -1))
    setCursor(previous.cursor)
  }

  const previewPitch = (value: ReentryPitch) => {
    const measure = current?.measureIndex ?? pitchEnd
    if (measure === undefined) return
    const midi = poentaroWasm().pitchInputTone(source, part, measure, value)
    if (midi !== undefined) playTone(midi)
  }

  const handleKey = (key: string) => {
    if (key === 'arrowleft' || key === 'arrowright') {
      setCursor((position) =>
        Math.max(
          0,
          Math.min(steps.length, position + (key === 'arrowleft' ? -1 : 1)),
        ),
      )
    } else if (key === 'backspace') {
      undoPitch()
    } else if (key === ' ') {
      pitch()
    } else if (key === '0') {
      pitch('rest')
    } else if (Object.hasOwn(keyboard.keys, key)) {
      const value = keyboard.keys[key]
      if (!value) return false
      previewPitch(value)
      pitch(value)
    } else return false
    return true
  }

  const selectNote = ({ sourcePartIndex, noteId }: NoteCellIn) => {
    const spans = pitchPreview?.spans.filter(
      (span) =>
        span.sourcePartIndex === sourcePartIndex && span.noteId === noteId,
    )
    const next = steps.findIndex(({ ranges }) =>
      spans?.some(
        ({ start, end }) =>
          start !== undefined &&
          end !== undefined &&
          ranges.some(
            ({ startByte, endByte }) => start < endByte && end > startByte,
          ),
      ),
    )
    if (next < 0) return false
    setCursor(next)
    return true
  }

  return {
    keyboard,
    cursor,
    current,
    completedTarget: current ? undefined : steps.at(-1),
    draft,
    preview: pitchPreview,
    setupTarget:
      setup?.cursor === undefined ? undefined : setup.steps[setup.cursor],
    start: () => {
      if (setup?.cursor === undefined) return false
      setSteps(setup.steps)
      setCursor(setup.cursor)
      return true
    },
    handleKey,
    previewPitch,
    selectNote,
  }
}
