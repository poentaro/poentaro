import { HOVERED } from '../injectPreviewInteractionStyles'
import type { HitTargetRole } from '../poentaroWasm'
import {
  hitTargetsAtPoint,
  type PlacedHitTarget,
  paintLayer,
} from './previewHitTargets'

/** Roles with a hover fill. A measure has none: its target spans the whole
 * measure, under the notes. */
const HAS_HOVER_FILL: ReadonlySet<HitTargetRole> = new Set([
  'note-click-target',
  'lyric-click-target',
  'bar-number-click-target',
  'bar-line-click-target',
  'part-label-click-target',
  'lyric-label-click-target',
])

function stackKey(stack: PlacedHitTarget[]): string {
  return stack
    .map(({ target }) => `${target.role}${JSON.stringify(target.tag)}`)
    .join('|')
}

/**
 * Lights the hit target under the pointer and sets the pointer cursor over
 * a target, since hit targets are data that CSS `:hover` can't see. Calls
 * `onChange` with the topmost target whenever the targets under the pointer
 * change, and with `undefined` when it leaves `container`. Returns the
 * cleanup.
 */
export function trackPreviewHover(
  container: HTMLElement,
  onChange: (event: MouseEvent, top: PlacedHitTarget | undefined) => void,
): () => void {
  let lastKey: string | undefined
  let lastMove: MouseEvent | undefined
  let painted: SVGRectElement | undefined
  const show = (event: MouseEvent, stack: PlacedHitTarget[]) => {
    const top = stack[0]
    ;[painted] = paintLayer(
      container,
      'hover',
      top && HAS_HOVER_FILL.has(top.target.role)
        ? [{ placed: top, groupAttributes: { [HOVERED]: '' } }]
        : [],
    )
    container.style.cursor =
      top === undefined
        ? ''
        : top.target.role === 'bar-line-click-target'
          ? 'col-resize'
          : 'pointer'
    onChange(event, top)
  }
  const handleMouseMove = (event: MouseEvent) => {
    lastMove = event
    const stack = hitTargetsAtPoint(event.clientX, event.clientY)
    const key = stackKey(stack)
    if (key === lastKey) return
    lastKey = key
    show(event, stack)
  }
  const handleMouseLeave = (event: MouseEvent) => {
    lastKey = undefined
    lastMove = undefined
    painted = undefined
    paintLayer(container, 'hover', [])
    container.style.cursor = ''
    onChange(event, undefined)
  }
  // A re-render can replace the page under a still pointer, taking the
  // painted hover with it; paint it again on the new page.
  const repaintReplacedHover = new MutationObserver(() => {
    if (painted && !painted.isConnected && lastMove) {
      lastKey = undefined
      handleMouseMove(lastMove)
    }
  })
  repaintReplacedHover.observe(container, { childList: true, subtree: true })
  container.addEventListener('mousemove', handleMouseMove)
  container.addEventListener('mouseleave', handleMouseLeave)
  return () => {
    repaintReplacedHover.disconnect()
    container.removeEventListener('mousemove', handleMouseMove)
    container.removeEventListener('mouseleave', handleMouseLeave)
  }
}
