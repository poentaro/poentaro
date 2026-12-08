import { expect, type Locator, type Page } from '@playwright/test'
import { tagSelector } from '../src/dataAttributes'
import type { HitTargetRole, Tag } from '../src/poentaroWasm'

/**
 * The preview draws no element for its click, hover and playback areas:
 * each page's `<svg>` carries them as data (`poentaroHitTargets`, see
 * `src/components/previewHitTargets.ts`). This finds them there and drives
 * the mouse at their position, with the subset of `Locator`'s API the steps
 * use. What is lit (selected, hovered, sounding) is still drawn, so assert
 * on that with ordinary locators, e.g. `[data-tag="note"][data-note-range-selected]`.
 */

type TagFields<K extends Tag['tag']> = Partial<Extract<Tag, { tag: K }>['val']>

export interface Box {
  x: number
  y: number
  width: number
  height: number
}

interface Found extends Box {
  tag: Tag
  /** The page's index among every `<svg>` in the document. */
  svgIndex: number
}

interface Query {
  role: HitTargetRole
  fields: Record<string, unknown>
  /** Only pages inside the `withinIndex`th element matching this. */
  within?: string
  withinIndex?: number
}

/** The `Tag` kind each role's targets carry. */
const TAG_OF_ROLE = {
  'playback-cursor-rect': 'note',
  'playback-lyric-rect': 'playback-lyric',
  'note-click-target': 'note',
  'lyric-click-target': 'lyric',
  'measure-click-target': 'measure',
  'bar-number-click-target': 'bar-number',
  'bar-line-click-target': 'bar-line',
  'part-label-click-target': 'part-label',
  'lyric-label-click-target': 'lyric-label',
} as const satisfies Record<HitTargetRole, Tag['tag']>

type Pick = { kind: 'all' } | { kind: 'nth'; index: number }

function findTargets(page: Page, query: Query): Promise<Found[]> {
  return page.evaluate(({ role, fields, within, withinIndex }) => {
    type Target = {
      x: number
      y: number
      width: number
      height: number
      role: string
      tag: { tag: string; val: Record<string, unknown> }
    }
    const root = within
      ? document.querySelectorAll(within)[withinIndex ?? 0]
      : document
    const svgs = Array.from(root?.querySelectorAll('svg') ?? []) as (Element & {
      poentaroHitTargets?: Target[]
      getScreenCTM(): DOMMatrix | null
    })[]
    const allSvgs = Array.from(document.querySelectorAll('svg'))
    return svgs.flatMap((svg) => {
      const svgIndex = allSvgs.indexOf(svg as SVGSVGElement)
      const matrix = svg.getScreenCTM()
      if (!svg.poentaroHitTargets || !matrix) return []
      return svg.poentaroHitTargets
        .filter(
          (target) =>
            target.role === role &&
            Object.entries(fields).every(
              ([field, value]) =>
                value === undefined || target.tag.val[field] === value,
            ),
        )
        .map((target) => {
          const topLeft = new DOMPoint(target.x, target.y).matrixTransform(
            matrix,
          )
          const bottomRight = new DOMPoint(
            target.x + target.width,
            target.y + target.height,
          ).matrixTransform(matrix)
          return {
            x: topLeft.x,
            y: topLeft.y,
            width: bottomRight.x - topLeft.x,
            height: bottomRight.y - topLeft.y,
            tag: target.tag,
            svgIndex,
          }
        })
    })
  }, query) as Promise<Found[]>
}

/** Scrolls the page so a found target is in view, by scrolling a
 * throwaway rect laid over it. */
function scrollIntoView(page: Page, found: Found) {
  return page.evaluate((found) => {
    const svg = document.querySelectorAll('svg')[found.svgIndex]
    const toPage = svg?.getScreenCTM()?.inverse()
    if (!svg || !toPage) return
    const from = new DOMPoint(found.x, found.y).matrixTransform(toPage)
    const to = new DOMPoint(
      found.x + found.width,
      found.y + found.height,
    ).matrixTransform(toPage)
    const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect')
    rect.setAttribute('x', String(from.x))
    rect.setAttribute('y', String(from.y))
    rect.setAttribute('width', String(to.x - from.x))
    rect.setAttribute('height', String(to.y - from.y))
    rect.setAttribute('fill', 'none')
    svg.appendChild(rect)
    rect.scrollIntoView({ block: 'center', inline: 'nearest' })
    rect.remove()
  }, found)
}

function isInside(box: Box, viewport: { width: number; height: number }) {
  const x = box.x + box.width / 2
  const y = box.y + box.height / 2
  return x >= 0 && y >= 0 && x <= viewport.width && y <= viewport.height
}

/** Hit targets of one role, optionally narrowed by their tag's fields. */
export class PreviewTarget {
  private readonly page: Page
  private readonly query: Query
  private readonly pick: Pick

  constructor(page: Page, query: Query, pick: Pick = { kind: 'all' }) {
    this.page = page
    this.query = query
    this.pick = pick
  }

  private async all(): Promise<Found[]> {
    const found = await findTargets(this.page, this.query)
    if (this.pick.kind === 'all') return found
    const index =
      this.pick.index < 0 ? found.length + this.pick.index : this.pick.index
    const one = found[index]
    return one ? [one] : []
  }

  /** Only the targets on pages inside the `index`th element matching
   * `selector`. */
  within(selector: string, index = 0): PreviewTarget {
    return new PreviewTarget(
      this.page,
      { ...this.query, within: selector, withinIndex: index },
      this.pick,
    )
  }

  nth(index: number): PreviewTarget {
    return new PreviewTarget(this.page, this.query, { kind: 'nth', index })
  }

  first(): PreviewTarget {
    return this.nth(0)
  }

  last(): PreviewTarget {
    return this.nth(-1)
  }

  async count(): Promise<number> {
    return (await this.all()).length
  }

  /** The matches' tags, in page then paint order. */
  async tags(): Promise<Tag[]> {
    return (await this.all()).map(({ tag }) => tag)
  }

  /** Scrolls the first match into view. */
  async scrollIntoViewIfNeeded(): Promise<void> {
    await this.center()
  }

  /** The share of the first match's box that is visible: inside the
   * viewport and not clipped by a scrolling ancestor, as Playwright's
   * `toBeInViewport` measures it. */
  async visibleRatio(): Promise<number> {
    const [found] = await this.all()
    if (!found) return 0
    return this.page.evaluate((found) => {
      const svg = document.querySelectorAll('svg')[found.svgIndex]
      let left = found.x
      let top = found.y
      let right = found.x + found.width
      let bottom = found.y + found.height
      const clip = (r: {
        left: number
        top: number
        right: number
        bottom: number
      }) => {
        left = Math.max(left, r.left)
        top = Math.max(top, r.top)
        right = Math.min(right, r.right)
        bottom = Math.min(bottom, r.bottom)
      }
      clip({ left: 0, top: 0, right: innerWidth, bottom: innerHeight })
      for (let el = svg?.parentElement; el; el = el.parentElement) {
        if (getComputedStyle(el).overflow !== 'visible') {
          clip(el.getBoundingClientRect())
        }
      }
      const area = found.width * found.height
      if (area <= 0) return 0
      return (Math.max(0, right - left) * Math.max(0, bottom - top)) / area
    }, found)
  }

  /** Whether at least `ratio` of the first match is visible (any of it, by
   * default). */
  async inViewport(ratio = 0): Promise<boolean> {
    const visible = await this.visibleRatio()
    return ratio === 0 ? visible > 0 : visible >= ratio
  }

  /** Asserts that the first match is (or, with `present` false, is not) in
   * the viewport. */
  async expectInViewport(
    present = true,
    options: { timeout?: number; ratio?: number } = {},
  ) {
    await expect
      .poll(() => this.inViewport(options.ratio), { timeout: options.timeout })
      .toBe(present)
  }

  /** The mouse cursor shown over the first match. */
  async cursor(): Promise<string> {
    const { x, y } = await this.center()
    return this.page.evaluate(
      ({ x, y }) => {
        const element = document.elementFromPoint(x, y)
        return element ? getComputedStyle(element).cursor : ''
      },
      { x, y },
    )
  }

  /** Asserts that the first match's tag has `field` equal to `value`. */
  async expectField(field: string, value: unknown): Promise<void> {
    await expect
      .poll(async () => {
        const [tag] = await this.tags()
        return tag ? (tag.val as Record<string, unknown>)[field] : undefined
      })
      .toBe(value)
  }

  /** The matches' boxes in viewport coordinates. */
  async boxes(): Promise<Box[]> {
    return (await this.all()).map(({ x, y, width, height }) => ({
      x,
      y,
      width,
      height,
    }))
  }

  async boundingBox(): Promise<Box | null> {
    const [box] = await this.boxes()
    return box ?? null
  }

  async toHaveCount(count: number, options: { timeout?: number } = {}) {
    await expect.poll(() => this.count(), options).toBe(count)
  }

  /** The drawn (lit) elements of these targets carrying `flag`, an
   * attribute selector body such as `'data-note-range-selected'` or
   * `'fill="rgba(220,38,38,0.25)"'`, on their group or rect. Only what is
   * selected, hovered or sounding is drawn. */
  lit(flag: string, fields = this.query.fields): Locator {
    const group = `[data-hit-overlay] ${tagSelector(
      TAG_OF_ROLE[this.query.role],
      fields,
    )}`
    const variant = `[data-variant="${this.query.role}"]`
    return this.page.locator(
      `${group}[${flag}] > ${variant}, ${group} > ${variant}[${flag}]`,
    )
  }

  /** Asserts that the target is (or, with `present` false, is not) drawn
   * with `flag`. */
  async expectLit(
    flag: string,
    present = true,
    options: { timeout?: number } = {},
  ): Promise<void> {
    // A picked (`nth`) target is told apart by its whole tag.
    const fields =
      this.pick.kind === 'nth'
        ? ((await this.tags())[0]?.val as Record<string, unknown> | undefined)
        : this.query.fields
    if (!fields) throw new Error(`No ${this.query.role} hit target`)
    const lit = expect(this.lit(flag, fields))
    await (present ? lit.not : lit).toHaveCount(0, options)
  }

  /** Waits until there is a match. */
  async waitFor(options: { timeout?: number } = {}): Promise<void> {
    await expect
      .poll(() => this.count(), {
        message: `a ${this.query.role} hit target`,
        ...options,
      })
      .toBeGreaterThan(0)
  }

  /** Waits for the first match, scrolls it into view and returns the
   * centre of its box. */
  async center(): Promise<{ x: number; y: number }> {
    await this.waitFor({ timeout: 10_000 })
    const viewport = this.page.viewportSize() ?? { width: 0, height: 0 }
    const [found] = await this.all()
    let box = await this.boundingBox()
    if (found && box && !isInside(box, viewport)) {
      await scrollIntoView(this.page, found)
      box = await this.boundingBox()
    }
    if (!box) throw new Error(`No ${this.query.role} hit target`)
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 }
  }

  async hover(): Promise<void> {
    const { x, y } = await this.center()
    await this.page.mouse.move(x, y)
  }

  async click(
    options: {
      modifiers?: ('Meta' | 'Control' | 'Shift' | 'Alt' | 'ControlOrMeta')[]
    } = {},
  ): Promise<void> {
    const { x, y } = await this.center()
    const modifiers = options.modifiers ?? []
    for (const key of modifiers) await this.page.keyboard.down(key)
    await this.page.mouse.click(x, y)
    for (const key of modifiers.toReversed()) await this.page.keyboard.up(key)
  }
}

/** The preview's `role` hit targets whose tag has the given fields, e.g.
 * `previewTarget(page, 'note-click-target', { sourcePartIndex: 0, noteId: 2 })`. */
export function previewTarget<K extends Tag['tag']>(
  page: Page,
  role: HitTargetRole,
  fields: TagFields<K> = {},
): PreviewTarget {
  return new PreviewTarget(page, { role, fields })
}
