import type { MouseEvent } from 'react'
import type { StaffMeasure } from '../poentaroWasm'
import type { PerformedRange } from './performedRange'
import type { PreviewAnchorState } from './previewAnchorState'
import {
  anchorAndCommit,
  cancelAnchor,
  commitAnchoredGesture,
} from './previewGestureSteps'
import type { MeasureRange } from './previewSelection'
import {
  type HandlePreviewClickArgs,
  measureClickableElementId,
} from './previewSelectionResolver'
import {
  applyPendingStaffMeasures,
  applyStaffMeasureHighlights,
  staffMeasureAtPoint,
} from './previewStaffMeasures'

function measureRangeOf({ measureIndex }: StaffMeasure): MeasureRange {
  return { start: measureIndex, end: measureIndex }
}

function performedRangeOf({
  measureIndex,
  sequenceEntryIndex,
}: StaffMeasure): PerformedRange | undefined {
  if (sequenceEntryIndex === undefined) return undefined
  const measure = { measureIndex, sequenceEntryIndex }
  return { start: measure, end: measure }
}

/**
 * The staff view's `mousedown` dispatch (`handlePreviewClick` hands off here
 * when `staffMeasures` is set): the same click-and-click gesture, but only
 * at measure granularity — Verovio's SVG has none of the numbered preview's
 * note/lyric/label click targets. A first click on a measure anchors
 * 'measure' mode, a second click on a measure commits
 * the range between them, and a click outside every measure cancels an
 * anchored gesture. Both commits go through the editor's selection exactly
 * like the numbered view's, which is what drives the staff highlight
 * (`useStaffMeasureHighlights`) and measure playback.
 */
export function handleStaffPreviewClick(
  e: MouseEvent<HTMLDivElement>,
  args: HandlePreviewClickArgs,
  measures: StaffMeasure[],
): void {
  const { anchorStateRef, previewPagesRef } = args
  const container = previewPagesRef.current
  const measure =
    container && staffMeasureAtPoint(container, measures, e.clientX, e.clientY)
  const anchorState = anchorStateRef.current
  if (!measure) {
    if (anchorState !== null) cancelAnchor(anchorStateRef, anchorState, args)
    return
  }
  e.preventDefault()
  const range = measureRangeOf(measure)
  const performedRange = performedRangeOf(measure)
  const id = measureClickableElementId(range)
  if (anchorState?.mode === 'measure') {
    commitAnchoredGesture(
      anchorState,
      { x: e.clientX, y: e.clientY },
      id,
      performedRange,
      args,
    )
    return
  }
  const newState: NonNullable<PreviewAnchorState> = {
    mode: 'measure',
    anchor: range,
    current: range,
    anchorId: id,
    performedRange,
  }
  anchorAndCommit(anchorStateRef, newState, args)
  // The editor-driven highlight yields to the anchored gesture (see
  // `useStaffMeasureHighlights`), so paint the anchor here.
  if (container) applyStaffMeasureHighlights(container, measures, [range])
}

/** The staff view's hover preview between the two clicks: paints the span
 * from the anchored measure to the one under the pointer (in the pending
 * color, via the container's `data-pending-selection`). Off every measure,
 * the last hovered one is kept, like the numbered view's measure mode, and
 * nothing is repainted until the hovered measure changes. */
export function hoverStaffMeasure(
  container: HTMLElement,
  measures: StaffMeasure[],
  anchorState: NonNullable<PreviewAnchorState>,
  x: number,
  y: number,
): void {
  if (anchorState.mode !== 'measure') return
  const measure = staffMeasureAtPoint(container, measures, x, y)
  if (!measure) return
  const range = measureRangeOf(measure)
  if (range.start === anchorState.current.start) return
  anchorState.current = range
  applyPendingStaffMeasures(
    container,
    measures,
    anchorState.anchor,
    anchorState.current,
  )
}
