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
  measureRange: { start: number; end: number },
): { steps: PitchStep[]; cursor: number } {
  const result = poentaroWasm().listPitchInputSpans(source)
  if (result.tag !== 'ok') return { steps: [], cursor: -1 }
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
  const grouped = events.flatMap((event) => {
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
  const rangesInSelection = new Set(
    events
      .filter(
        ({ measureIndex }) =>
          measureIndex >= measureRange.start &&
          measureIndex <= measureRange.end,
      )
      .map(({ range }) => range.startByte),
  )
  const steps = grouped.filter(({ ranges }) =>
    ranges.some(({ startByte }) => rangesInSelection.has(startByte)),
  )
  const cursor = steps.findIndex(({ event, ranges }) => {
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
  return {
    cursor,
    steps: steps.map(({ event, ranges, tieFragments }) => ({
      measureIndex: Math.max(event.measureIndex, measureRange.start),
      ranges,
      tieFragments,
    })),
  }
}

export function remapPitchSteps(
  steps: PitchStep[],
  cursor: number,
  replacements: ByteRange[],
) {
  const changes = R.zip(steps[cursor]?.ranges ?? [], replacements).sort(
    ([left], [right]) => left.endByte - right.endByte,
  )
  return steps.map((step, index) => ({
    ...step,
    ranges:
      index === cursor
        ? replacements
        : step.ranges.map((range) => {
            const shared = changes.find(
              ([before]) =>
                before.startByte === range.startByte &&
                before.endByte === range.endByte,
            )
            if (shared) return shared[1]
            const preceding = changes.findLast(
              ([before]) => before.endByte <= range.startByte,
            )
            const shift = preceding
              ? preceding[1].endByte - preceding[0].endByte
              : 0
            return {
              startByte: range.startByte + shift,
              endByte: range.endByte + shift,
            }
          }),
  }))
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
