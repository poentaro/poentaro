import * as R from 'remeda'
import type { ActiveMeasure } from './playbackCursorPosition'
import { clientRectOf, hitTargetsIn } from './previewHitTargets'

/** A stretch along one axis, in client pixels. */
export interface Span {
  start: number
  end: number
}

/** Scroll offsets round to whole device pixels, so an edge can sit this far
 * outside the view and still count as in it. */
const TOLERANCE_PX = 1

const isWithin = (span: Span, view: Span) =>
  span.start >= view.start - TOLERANCE_PX && span.end <= view.end + TOLERANCE_PX

/**
 * How far to scroll so `view` holds every span or, when they can't all fit,
 * as many as possible. Zero when no scroll would show more of them than now,
 * so the score stays still while the same parts play on.
 */
export function scrollDistanceToShowMost(spans: Span[], view: Span): number {
  const viewSize = view.end - view.start
  // A span longer than the view can only show its beginning.
  const targets = spans.map(({ start, end }) => ({
    start,
    end: Math.min(end, start + viewSize),
  }))
  const best = R.firstBy(
    targets.map(({ start }) =>
      targets.filter((target) =>
        isWithin(target, { start, end: start + viewSize }),
      ),
    ),
    [(group) => group.length, 'desc'],
  )
  const shown = targets.filter((target) => isWithin(target, view))
  if (!best || shown.length >= best.length) return 0

  const start = Math.min(...best.map((target) => target.start))
  const end = Math.max(...best.map((target) => target.end))
  return (start + end) / 2 - (view.start + view.end) / 2
}

/**
 * The `cursors` inside the playing measure. A note tied across measures
 * lights all of them, so some of its cursors can sit on systems already
 * played or still to come. Falls back to every cursor when none is inside.
 */
export function cursorsInMeasure(
  container: HTMLElement,
  cursors: SVGRectElement[],
  measure: ActiveMeasure | undefined,
): SVGRectElement[] {
  if (!measure) return cursors
  const { measureIndex, sequenceEntryIndex } = measure
  const placed = hitTargetsIn(container, 'measure-click-target').find(
    ({ target: { tag } }) =>
      tag.tag === 'measure' &&
      tag.val.index <= measureIndex &&
      measureIndex <= tag.val.end &&
      (sequenceEntryIndex === undefined ||
        tag.val.sequenceEntryIndex === sequenceEntryIndex),
  )
  if (!placed) return cursors
  const box = clientRectOf(placed)
  const inside = cursors.filter((cursor) => {
    const { left, right, top, bottom } = cursor.getBoundingClientRect()
    const x = (left + right) / 2
    const y = (top + bottom) / 2
    return (
      cursor.ownerSVGElement === placed.svg &&
      x >= box.left &&
      x <= box.right &&
      y >= box.top &&
      y <= box.bottom
    )
  })
  return inside.length > 0 ? inside : cursors
}

/** Scrolls `container` to show as many of the sounding notes' cursors as fit. */
export function revealPlaybackCursors(
  container: HTMLElement,
  cursors: SVGRectElement[],
): void {
  const boxes = cursors
    .map((cursor) => cursor.getBoundingClientRect())
    // Screen view hides every page but one, and a hidden cursor has no box.
    .filter(({ width, height }) => width > 0 && height > 0)
  const bounds = container.getBoundingClientRect()
  const top = bounds.top + container.clientTop
  const left = bounds.left + container.clientLeft

  container.scrollTop += scrollDistanceToShowMost(
    boxes.map((box) => ({ start: box.top, end: box.bottom })),
    { start: top, end: top + container.clientHeight },
  )
  container.scrollLeft += scrollDistanceToShowMost(
    boxes.map((box) => ({ start: box.left, end: box.right })),
    { start: left, end: left + container.clientWidth },
  )
}
