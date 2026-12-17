import type { ClickableElementId, Tag } from '../poentaroWasm'
import { hitTargetsIn, tagMatches } from './previewHitTargets'

/**
 * The `ClickableElementId` a hit target's `Tag` stands for, used by the
 * point-based lookups in `previewSelection.ts`/`previewLabelSelection.ts`
 * and by hover.
 */
export function clickableElementIdFromTag(
  tag: Tag,
): ClickableElementId | undefined {
  switch (tag.tag) {
    case 'note':
    case 'lyric':
    case 'part-label':
    case 'lyric-label':
      return tag
    case 'measure':
    case 'bar-number':
      return {
        tag: 'measure',
        val: { measureIndexStart: tag.val.index, measureIndexEnd: tag.val.end },
      }
    case 'bar-line':
      return barLineMeasure(tag.val)
    case 'section-label':
    case 'guitar-diagram':
    case 'playback-lyric':
      return undefined
    default: {
      const exhaustiveCheck: never = tag
      throw new Error(
        `Unhandled Tag variant: ${JSON.stringify(exhaustiveCheck)}`,
      )
    }
  }
}

/** A bar line visually introduces the measure *after* it, so `next` wins
 * when present; a system's closing bar line has no `next` and falls back to
 * `prev`. Each names a single source-measure index, so this finds the
 * measure target holding it (by its leading index for `next`, trailing for
 * `prev`) to recover a merged multi-measure rest's whole range. */
function barLineMeasure({
  measureIndexNext,
  measureIndexPrev,
  sequenceEntryIndex,
}: Extract<Tag, { tag: 'bar-line' }>['val']): ClickableElementId | undefined {
  if (measureIndexNext === undefined && measureIndexPrev === undefined) {
    return undefined
  }
  const measure = hitTargetsIn(document, 'measure-click-target')
    .map(({ target }) => target.tag)
    .find((tag) =>
      measureIndexNext !== undefined
        ? tagMatches(tag, 'measure', {
            index: measureIndexNext,
            sequenceEntryIndex,
          })
        : tagMatches(tag, 'measure', {
            end: measureIndexPrev,
            sequenceEntryIndex,
          }),
    )
  if (measure?.tag !== 'measure') return undefined
  return {
    tag: 'measure',
    val: {
      measureIndexStart: measure.val.index,
      measureIndexEnd: measure.val.end,
    },
  }
}
