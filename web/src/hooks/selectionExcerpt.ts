import type { ExportExcerpt } from '../poentaroWasm'
import type { MeasureSelection } from '../types'
import type { PreviewSelectionPlayback } from './useMeasureRangeSelection'
import type { SelectedSequenceRange } from './useSequenceNavigation'

export interface SelectionExcerpt {
  excerpt: ExportExcerpt
  /** A `sequence` toolbar entry, which plays every part. */
  fromSequenceToolbar: boolean
}

/**
 * The measures Play Selection plays for `selected`, which the Selection
 * exports cover too:
 * - a selected `sequence` toolbar entry plays as that occurrence, with its
 *   `WITH`/`WITHOUT`/`ONLY`, while the selection is still its measures;
 * - a preview selection on one copy of a repeated section plays that copy;
 * - anything else plays exactly as written, ignoring `sequence`.
 */
export function selectionExcerpt(
  selected: MeasureSelection,
  sequenceRange: SelectedSequenceRange | null,
  preview: PreviewSelectionPlayback,
): SelectionExcerpt {
  if (
    selected.sequenceSelection &&
    sequenceRange !== null &&
    sequenceRange.coveredMeasures.start === selected.start &&
    sequenceRange.coveredMeasures.end === selected.end
  )
    return {
      excerpt: {
        startIndex: sequenceRange.start,
        endIndex: sequenceRange.end,
        respectSequence: true,
        sequenceEntries: sequenceRange.entryRanges,
      },
      fromSequenceToolbar: true,
    }
  const performed = preview.performedRange
  if (performed !== undefined)
    return {
      excerpt: {
        startIndex: performed.start.measureIndex,
        endIndex: performed.end.measureIndex,
        respectSequence: true,
        sequenceEntries: [
          {
            start: performed.start.sequenceEntryIndex,
            end: performed.end.sequenceEntryIndex,
          },
        ],
      },
      fromSequenceToolbar: false,
    }
  return {
    excerpt: {
      startIndex: selected.start,
      endIndex: selected.end,
      respectSequence: false,
      sequenceEntries: undefined,
    },
    fromSequenceToolbar: false,
  }
}
