import { tagFromElement, tagSelector } from '../dataAttributes'
import type { LyricCellIn, NoteCellIn, Tag } from '../poentaroWasm'
import { clickableElementIdFromTag } from './clickableElementId'
import { hitTargetsAtPoint, hitTargetsIn } from './previewHitTargets'

/** One rendered note/rest, keyed the same way as the `note` `Tag`. */
export type NoteCell = NoteCellIn

/**
 * Generic hit-test behind `getNoteAtPoint`/`getLyricAtPoint`/
 * `getPartLabelAtPoint`/`getLyricLabelAtPoint`: the topmost hit target
 * under `(x, y)`, if it is a `tagType` one, as a `ClickableElementId`.
 */
export function getClickableElementIdAtPoint(
  x: number,
  y: number,
  tagType: Tag['tag'],
) {
  const top = hitTargetsAtPoint(x, y)[0]
  if (top?.target.tag.tag !== tagType) return undefined
  return clickableElementIdFromTag(top.target.tag)
}

export function getSectionLabelAtPoint(
  x: number,
  y: number,
): string | undefined {
  const el = document.elementFromPoint(x, y)
  if (!el) return undefined
  const group = el.closest(tagSelector('section-label'))
  if (!group) return undefined
  const tag = tagFromElement(group)
  return tag?.tag === 'section-label' ? tag.val.label : undefined
}

export interface MeasureRange {
  start: number
  end: number
}

/** Adapts a `ClickableElementId`'s `'measure'` variant to `MeasureRange`, or
 * `undefined` if `id` is some other kind. */
function measureRangeFromId(
  id: ReturnType<typeof clickableElementIdFromTag>,
): MeasureRange | undefined {
  if (id?.tag !== 'measure') return undefined
  return { start: id.val.measureIndexStart, end: id.val.measureIndexEnd }
}

/**
 * The measure range of the bar line under the point (`Tag::BarLine`), or
 * `undefined` when the point isn't on one, so callers can fall through.
 * `previewClickHandler.ts` checks it before its Cmd/Ctrl gate: grabbing the
 * divider is an unambiguous request to select measures.
 */
export function getBarLineMeasureAtPoint(
  x: number,
  y: number,
): MeasureRange | undefined {
  return measureRangeFromId(getClickableElementIdAtPoint(x, y, 'bar-line'))
}

/** The measure range of the bar number under the point (`Tag::BarNumber`),
 * an unconditional measure selection like `getBarLineMeasureAtPoint`. */
export function getBarNumberMeasureAtPoint(
  x: number,
  y: number,
): MeasureRange | undefined {
  return measureRangeFromId(getClickableElementIdAtPoint(x, y, 'bar-number'))
}

/**
 * The inclusive measure range of every rendered system, read off the part
 * labels: every part label in a system carries that system's
 * `measureIndexStart`/`measureIndexEnd`. Feeds `resolveSystemSelectionRange`.
 */
export function renderedSystems(container: HTMLElement): MeasureRange[] {
  const systems = new Map<string, MeasureRange>()
  for (const { target } of hitTargetsIn(container, 'part-label-click-target')) {
    if (target.tag.tag !== 'part-label') continue
    const { measureIndexStart: start, measureIndexEnd: end } = target.tag.val
    systems.set(`${start}:${end}`, { start, end })
  }
  return [...systems.values()]
}

/** The measure under the point: a bar line's, else the measure or bar
 * number target anywhere in the stack, since note and lyric targets are
 * painted over the measure's. */
export function getMeasureAtPoint(
  x: number,
  y: number,
): MeasureRange | undefined {
  const barLineRange = getBarLineMeasureAtPoint(x, y)
  if (barLineRange) return barLineRange
  return hitTargetsAtPoint(x, y)
    .map(({ target }) =>
      target.tag.tag === 'measure' || target.tag.tag === 'bar-number'
        ? measureRangeFromId(clickableElementIdFromTag(target.tag))
        : undefined,
    )
    .find((range) => range !== undefined)
}

/** The note/rest under the given point, if any. */
export function getNoteAtPoint(x: number, y: number): NoteCell | undefined {
  const id = getClickableElementIdAtPoint(x, y, 'note')
  return id?.tag === 'note' ? id.val : undefined
}

/** One rendered lyric syllable, keyed the same way as `Tag::Lyric`. Kept
 * apart from `NoteCell`: a lyric cell and a note cell with the same note
 * number are not interchangeable (see `lyric_spans::LyricCell`). */
export type LyricCell = LyricCellIn

/** The lyric syllable under the given point, if any. Its target is painted
 * over the wider note target covering the same lyric row, so it wins. */
export function getLyricAtPoint(x: number, y: number): LyricCell | undefined {
  const id = getClickableElementIdAtPoint(x, y, 'lyric')
  return id?.tag === 'lyric' ? id.val : undefined
}
