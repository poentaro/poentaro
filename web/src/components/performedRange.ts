import type { Tag } from '../poentaroWasm'
import { clickableElementIdFromTag } from './clickableElementId'
import type { PreviewAnchorState } from './previewAnchorState'
import { hitTargetsAtPoint, hitTargetsIn } from './previewHitTargets'

/** One written measure as played in one `sequence` entry. */
export interface PerformedMeasure {
  sequenceEntryIndex: number
  measureIndex: number
}

/** The occurrences a selection was made on, both ends inclusive. The
 * selection's cells are written identities, which every copy of a repeated
 * section shares, so this is what tells playback which copy was clicked. */
export interface PerformedRange {
  start: PerformedMeasure
  end: PerformedMeasure
}

/** Entries play in order, and so do the measures inside one. */
function comparePerformed(a: PerformedMeasure, b: PerformedMeasure): number {
  return (
    a.sequenceEntryIndex - b.sequenceEntryIndex ||
    a.measureIndex - b.measureIndex
  )
}

function performedRangeFrom(
  startEntry: number | undefined,
  startMeasure: number,
  endEntry: number | undefined,
  endMeasure: number,
): PerformedRange | undefined {
  if (startEntry === undefined || endEntry === undefined) return undefined
  return {
    start: { sequenceEntryIndex: startEntry, measureIndex: startMeasure },
    end: { sequenceEntryIndex: endEntry, measureIndex: endMeasure },
  }
}

/** The occurrences a hit target covers, or `undefined` for one that names
 * none: the score is in written order, or the target is a note or syllable,
 * whose measure's own target lies under it. */
function performedRangeOfTag(tag: Tag): PerformedRange | undefined {
  switch (tag.tag) {
    case 'measure':
    case 'bar-number': {
      const { index, end, sequenceEntryIndex: entry } = tag.val
      return performedRangeFrom(entry, index, entry, end)
    }
    case 'part-label':
    case 'lyric-label':
      return performedRangeFrom(
        tag.val.sequenceEntryIndexStart,
        tag.val.measureIndexStart,
        tag.val.sequenceEntryIndexEnd,
        tag.val.measureIndexEnd,
      )
    case 'bar-line': {
      const entry = tag.val.sequenceEntryIndex
      const id = clickableElementIdFromTag(tag)
      return id?.tag === 'measure'
        ? performedRangeFrom(
            entry,
            id.val.measureIndexStart,
            entry,
            id.val.measureIndexEnd,
          )
        : undefined
    }
    default:
      return undefined
  }
}

/** The occurrences under a client point. */
function performedRangeAtPoint(
  x: number,
  y: number,
): PerformedRange | undefined {
  return hitTargetsAtPoint(x, y)
    .map(({ target }) => performedRangeOfTag(target.tag))
    .find((range) => range !== undefined)
}

/** `range` widened to the whole systems it touches, read off their part
 * labels. */
function widenToSystems(
  container: ParentNode,
  range: PerformedRange,
): PerformedRange {
  const systems = hitTargetsIn(container, 'part-label-click-target').flatMap(
    ({ target }) => performedRangeOfTag(target.tag) ?? [],
  )
  const systemOf = (measure: PerformedMeasure) =>
    systems.find(
      ({ start, end }) =>
        comparePerformed(start, measure) <= 0 &&
        comparePerformed(measure, end) <= 0,
    )
  return {
    start: systemOf(range.start)?.start ?? range.start,
    end: systemOf(range.end)?.end ?? range.end,
  }
}

/** The occurrences a click at `(x, y)` selects in `mode`. */
export function performedRangeForClick(
  container: ParentNode | null,
  mode: NonNullable<PreviewAnchorState>['mode'],
  { x, y }: { x: number; y: number },
): PerformedRange | undefined {
  const range = performedRangeAtPoint(x, y)
  const wholeSystems =
    mode === 'bar-number-system' || mode === 'part-label-system'
  return range && container && wholeSystems
    ? widenToSystems(container, range)
    : range
}

/** Everything performed from one click's occurrences through the other's,
 * in either order; `undefined` when either end's isn't known. */
export function spanPerformedRanges(
  a: PerformedRange | undefined,
  b: PerformedRange | undefined,
): PerformedRange | undefined {
  if (!a || !b) return undefined
  return {
    start: comparePerformed(a.start, b.start) <= 0 ? a.start : b.start,
    end: comparePerformed(a.end, b.end) >= 0 ? a.end : b.end,
  }
}
