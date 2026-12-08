import { groupAttributesForTag } from '../dataAttributes'
import type { HitTarget, HitTargetRole, Tag } from '../poentaroWasm'

/**
 * A page's invisible click, hover and playback areas arrive as data
 * (`SvgDocument.hitTargets`), not SVG elements: a big score has thousands of
 * them, and as elements the browser styled, laid out and hit-tested every
 * one on every page. This module hit-tests against that data, and draws an
 * element only for a target that is lit (hovered, selected, sounding), with
 * the same `<g data-tag …><rect data-variant …/></g>` shape the old
 * elements had, so the fill CSS and e2e assertions read it the same way.
 */

/** A rendered page `<svg>` with its hit targets attached. The property is
 * also what e2e reads to find a target's position (`e2e/previewTargets.ts`). */
export type PageSvg = SVGSVGElement & {
  poentaroHitTargets?: readonly HitTarget[]
}

/** One hit target and the page it sits on. */
export interface PlacedHitTarget {
  svg: PageSvg
  target: HitTarget
}

/** Whether a role answers the pointer. The playback rects only light up
 * while their note sounds; they never took clicks. */
const ANSWERS_POINTER = {
  'playback-cursor-rect': false,
  'playback-lyric-rect': false,
  'note-click-target': true,
  'lyric-click-target': true,
  'measure-click-target': true,
  'bar-number-click-target': true,
  'bar-line-click-target': true,
  'part-label-click-target': true,
  'lyric-label-click-target': true,
} as const satisfies Record<HitTargetRole, boolean>

/** Attaches a page's hit targets to its `<svg>`. */
export function setPageHitTargets(
  svg: SVGSVGElement | null,
  targets: readonly HitTarget[],
): void {
  if (svg) (svg as PageSvg).poentaroHitTargets = targets
}

function pageSvgs(root: ParentNode): PageSvg[] {
  return Array.from(root.querySelectorAll<PageSvg>('svg')).filter(
    (svg) => svg.poentaroHitTargets !== undefined,
  )
}

/** Every hit target on every page inside `root`, in page then paint order,
 * optionally only those of `role`. */
export function hitTargetsIn(
  root: ParentNode,
  role?: HitTargetRole,
): PlacedHitTarget[] {
  return pageSvgs(root).flatMap((svg) =>
    (svg.poentaroHitTargets ?? [])
      .filter((target) => role === undefined || target.role === role)
      .map((target) => ({ svg, target })),
  )
}

function contains(target: HitTarget, x: number, y: number): boolean {
  return (
    x >= target.x &&
    x <= target.x + target.width &&
    y >= target.y &&
    y <= target.y + target.height
  )
}

/** The page under a client point, and the point in that page's own
 * coordinates. */
function pageAtPoint(
  clientX: number,
  clientY: number,
): { svg: PageSvg; x: number; y: number } | undefined {
  const svg = document
    .elementFromPoint(clientX, clientY)
    ?.closest<PageSvg>('svg')
  const matrix = svg?.getScreenCTM()?.inverse()
  if (!svg?.poentaroHitTargets || !matrix) return undefined
  const point = new DOMPoint(clientX, clientY).matrixTransform(matrix)
  return { svg, x: point.x, y: point.y }
}

/** The pointer-answering hit targets under a client point, topmost first:
 * what `elementsFromPoint` returned when they were elements. */
export function hitTargetsAtPoint(
  clientX: number,
  clientY: number,
): PlacedHitTarget[] {
  const page = pageAtPoint(clientX, clientY)
  if (!page) return []
  return (page.svg.poentaroHitTargets ?? [])
    .filter(
      (target) =>
        ANSWERS_POINTER[target.role] && contains(target, page.x, page.y),
    )
    .reverse()
    .map((target) => ({ svg: page.svg, target }))
}

/** The topmost pointer-answering hit target under a client point. */
export function topHitTargetAtPoint(
  clientX: number,
  clientY: number,
): PlacedHitTarget | undefined {
  return hitTargetsAtPoint(clientX, clientY)[0]
}

/** A hit target's box in client coordinates. */
export function clientRectOf({ svg, target }: PlacedHitTarget): DOMRect {
  const matrix = svg.getScreenCTM()
  if (!matrix) return new DOMRect()
  const topLeft = new DOMPoint(target.x, target.y).matrixTransform(matrix)
  const bottomRight = new DOMPoint(
    target.x + target.width,
    target.y + target.height,
  ).matrixTransform(matrix)
  return new DOMRect(
    topLeft.x,
    topLeft.y,
    bottomRight.x - topLeft.x,
    bottomRight.y - topLeft.y,
  )
}

/** The kinds of lit target, bottom to top. Each paints into its own group
 * (drawn last on each page by `renderSvgDocument`), so lighting one kind
 * never clears another. */
export const OVERLAY_LAYERS = [
  'playback-note',
  'playback-lyric',
  'reveal',
  'note-range',
  'lyric-range',
  'part-label-range',
  'lyric-label-range',
  'score-input',
  'hover',
] as const

export type OverlayLayer = (typeof OVERLAY_LAYERS)[number]

/** One target to light, with the extra attributes its group or rect gets
 * (e.g. a selection flag, or a playback `fill`). */
export interface LitTarget {
  placed: PlacedHitTarget
  groupAttributes?: Record<string, string>
  rectAttributes?: Record<string, string>
}

const SVG_NS = 'http://www.w3.org/2000/svg'

/** Rects that sit edge to edge with their neighbours get square corners,
 * so two lit neighbours leave no gap between them. */
const SQUARE_CORNERS: ReadonlySet<HitTargetRole> = new Set([
  'lyric-click-target',
  'playback-lyric-rect',
])

function layerSelector(layer: OverlayLayer): string {
  return `[data-hit-overlay-layer="${layer}"]`
}

function setAttributes(element: Element, attributes: Record<string, string>) {
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, value)
  }
}

function litElement({
  placed: { target },
  groupAttributes = {},
  rectAttributes = {},
}: LitTarget): SVGGElement {
  const group = document.createElementNS(SVG_NS, 'g')
  setAttributes(group, {
    ...Object.fromEntries(
      Object.entries(groupAttributesForTag(target.tag)).map(([k, v]) => [
        k,
        String(v),
      ]),
    ),
    ...groupAttributes,
  })
  const rect = document.createElementNS(SVG_NS, 'rect')
  setAttributes(rect, {
    'data-variant': target.role,
    x: String(target.x),
    y: String(target.y),
    width: String(target.width),
    height: String(target.height),
    fill: 'transparent',
    ...(SQUARE_CORNERS.has(target.role) ? {} : { rx: '2' }),
    ...rectAttributes,
  })
  group.appendChild(rect)
  return group
}

/** Replaces what `layer` lights on every page inside `root` with `lit`, and
 * returns the lit rects in the same order. */
export function paintLayer(
  root: ParentNode,
  layer: OverlayLayer,
  lit: LitTarget[],
): SVGRectElement[] {
  for (const svg of pageSvgs(root)) {
    svg.querySelector(layerSelector(layer))?.replaceChildren()
  }
  return lit.flatMap((target) => {
    const group = target.placed.svg.querySelector(layerSelector(layer))
    if (!group) return []
    const element = litElement(target)
    group.appendChild(element)
    return [element.firstElementChild as SVGRectElement]
  })
}

/** Whether a hit target's tag has the given kind and fields, e.g.
 * `tagMatches(tag, 'note', { sourcePartIndex: 0, noteId: 3 })`. */
export function tagMatches<K extends Tag['tag']>(
  tag: Tag,
  kind: K,
  fields: Partial<Extract<Tag, { tag: K }>['val']> = {},
): tag is Extract<Tag, { tag: K }> {
  if (tag.tag !== kind) return false
  const value = tag.val as Record<string, unknown>
  return Object.entries(fields).every(
    ([field, expected]) => expected === undefined || value[field] === expected,
  )
}
