import type { RhythmRecordingTail, RhythmTake } from '../poentaroWasm'
import type {
  EditorSelection,
  MeasureSelection,
  PlayScoreInputRange,
} from '../types'

export interface RhythmInputTake
  extends Pick<RhythmTake, 'source' | 'onsets' | 'lastMeasure'> {
  part: string
}

export function applyRhythmTake(
  apply: (
    source: string,
    selection: EditorSelection[],
    take: RhythmInputTake,
    enterPitches?: boolean,
  ) => unknown,
  part: string,
  take: RhythmTake,
  enterPitches?: boolean,
) {
  const first = take.onsets[0]?.fragments[0]
  if (first) {
    apply(
      take.source,
      [{ start: first.startByte, end: first.endByte }],
      {
        source: take.source,
        onsets: take.onsets,
        lastMeasure: take.lastMeasure,
        part,
      },
      enterPitches,
    )
  }
}

export function playRhythmTake(
  play: PlayScoreInputRange,
  range: MeasureSelection,
  take: RhythmTake | undefined,
  tail: RhythmRecordingTail | undefined,
) {
  if (!take) return
  const appended = tail && take.lastMeasure > tail.lastWrittenMeasure
  play(
    range.start,
    take.lastMeasure,
    false,
    false,
    appended ? { source: take.source } : undefined,
  )
}
