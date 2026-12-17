import type { RefObject } from 'react'
import { useCallback } from 'react'
import type { SequenceEntryRange } from '../poentaroWasm'
import type { NoteCell } from '../utils/noteSpanSelection'
import type { PreviewSelectionPlayback } from './useMeasureRangeSelection'

type PlayMeasureRange = (
  mode: 'selection',
  startMeasureIndex: number,
  endMeasureIndex: number,
  extendToLastOccurrence: boolean,
  respectSequence: boolean,
  sequenceEntries?: SequenceEntryRange[],
  enabledTracksOverride?: string[],
  trimToSelectedNoteCells?: NoteCell[],
) => void

export function useOccurrencePlayback(
  playMeasureRange: PlayMeasureRange,
  previewSelectionPlaybackRef: RefObject<PreviewSelectionPlayback>,
) {
  // A preview selection on one copy of a repeated section plays that copy,
  // with its entry's `WITH`/`WITHOUT`/`ONLY`, not the first one written the
  // same way. Returns whether it played.
  // biome-ignore lint/correctness/useExhaustiveDependencies: previewSelectionPlaybackRef is a stable ref read at call time
  return useCallback(
    (partNames?: string[], trimToSelectedNoteCells?: NoteCell[]) => {
      const range = previewSelectionPlaybackRef.current.performedRange
      if (range === undefined) return false
      playMeasureRange(
        'selection',
        range.start.measureIndex,
        range.end.measureIndex,
        false,
        true,
        [
          {
            start: range.start.sequenceEntryIndex,
            end: range.end.sequenceEntryIndex,
          },
        ],
        partNames,
        trimToSelectedNoteCells,
      )
      return true
    },
    [playMeasureRange],
  )
}
