import * as R from 'remeda'
import type { ReentryPitch } from '../poentaroWasm'
import { type ByteRange, poentaroWasm, type RhythmTake } from '../poentaroWasm'
import type { NoteSpan } from '../types'

export interface RhythmInputTake extends Pick<RhythmTake, 'source' | 'onsets'> {
  part: string
}

export interface PitchStep {
  measureIndex: number
  ranges: ByteRange[]
  tieFragments: boolean
}

export function pitchInputSteps(
  source: string,
  part: string,
  selected: NoteSpan,
  take: RhythmInputTake | undefined,
): PitchStep[] {
  const result = poentaroWasm().listPitchInputSpans(source)
  if (result.tag !== 'ok') return []
  const events = result.val.spans.flatMap((event) =>
    event.partAbbreviation === part &&
    event.start !== undefined &&
    event.end !== undefined &&
    event.start < event.end
      ? [{ ...event, range: { startByte: event.start, endByte: event.end } }]
      : [],
  )
  const recorded = take?.part === part ? take.onsets : []
  const recordedStarts = new Map(
    recorded.flatMap(({ fragments }) =>
      fragments.map((range) => [range.startByte, fragments] as const),
    ),
  )
  const groups = R.groupBy(events, (event) => event.noteId)
  const steps = events.flatMap((event) => {
    const group = recordedStarts.get(event.range.startByte)
    if (group?.[0]?.startByte === event.range.startByte) {
      return [{ event, ranges: group, tieFragments: group.length > 1 }]
    }
    const tied = groups[event.noteId]
    if (group || tied?.[0] !== event) return []
    return [
      { event, ranges: tied.map(({ range }) => range), tieFragments: false },
    ]
  })
  const start = steps.findIndex(({ event, ranges }) => {
    if (selected.partAbbreviation === part && selected.start !== undefined) {
      return (
        ranges.some(
          ({ startByte, endByte }) =>
            selected.start !== undefined &&
            selected.start >= startByte &&
            selected.start < endByte,
        ) || event.range.startByte > selected.start
      )
    }
    return (
      event.measureIndex > selected.measureIndex ||
      (event.measureIndex === selected.measureIndex &&
        event.timing.offset + event.timing.duration > selected.timing.offset)
    )
  })
  return start === -1
    ? []
    : steps.slice(start).map(({ event, ranges, tieFragments }) => ({
        measureIndex: event.measureIndex,
        ranges,
        tieFragments,
      }))
}

export function shiftPitchSteps(
  steps: PitchStep[],
  after: number,
  shift: number,
) {
  return steps.map((step, index) =>
    index <= after
      ? step
      : {
          ...step,
          ranges: step.ranges.map(({ startByte, endByte }) => ({
            startByte: startByte + shift,
            endByte: endByte + shift,
          })),
        },
  )
}

export const pitchKeys: Record<string, ReentryPitch> = {
  a: { degree: 'six', octave: -1 },
  s: { degree: 'seven', octave: -1 },
  d: { degree: 'one', octave: 0 },
  f: { degree: 'two', octave: 0 },
  g: { degree: 'three', octave: 0 },
  h: { degree: 'four', octave: 0 },
  j: { degree: 'five', octave: 0 },
  k: { degree: 'six', octave: 0 },
  l: { degree: 'seven', octave: 0 },
  ';': { degree: 'one', octave: 1 },
  "'": { degree: 'two', octave: 1 },
}
