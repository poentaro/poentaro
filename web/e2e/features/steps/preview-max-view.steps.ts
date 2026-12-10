import { expect, type Page } from '@playwright/test'
import { previewTarget } from '../../previewTargets'
import { Given, Then, When } from './fixtures'

const MEASURE = "    [S] 1_ 2_ 3_ 4_ 5_ 6_ 7_ 1'_"

const SOURCE = [
  'metadata { title "Max View Test" },',
  '',
  'parts ["Soprano" [S]: notes],',
  '',
  'score """',
  '    (bpm=120 key=C4 time=4/4)',
  ...Array.from({ length: 80 }, () => [MEASURE, '']).flat(),
  '    """,',
].join('\n')

/** One part, so one part label per system. */
const systemLabels = (page: Page) =>
  previewTarget(page, 'part-label-click-target')

Given(
  'a score several A4 pages long is loaded for the max view',
  async ({ page }) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'max-view.poentaro',
          userFiles: { 'max-view.poentaro': src },
          bin: {},
          fileIds: { 'max-view.poentaro': crypto.randomUUID() },
        }),
      )
    }, SOURCE)
    await page.goto('/')
    await page.waitForSelector('.preview-page', { timeout: 15_000 })
  },
)

Given('the window is {int} pixels wide', async ({ page }, width: number) => {
  await page.setViewportSize({ width, height: 900 })
})

When(
  'I switch the preview to {string} view',
  async ({ page }, view: string) => {
    await page.getByTestId('page-view-toggle').click()
    await page.getByTestId(`page-view-toggle-${view}`).click()
  },
)

Then(
  'the preview shows more than {int} page(s)',
  async ({ page }, count: number) => {
    await expect
      .poll(() => page.locator('.preview-page').count())
      .toBeGreaterThan(count)
  },
)

Then('the preview shows 1 page as wide as the preview', async ({ page }) => {
  await expect(page.locator('.preview-page')).toHaveCount(1)
  await expect
    .poll(() =>
      page.evaluate(() => {
        const pages = document.querySelector('.preview-pages--max')
        const svg = document.querySelector('.preview-page svg')
        if (!pages || !svg) return Number.POSITIVE_INFINITY
        return Math.abs(svg.getBoundingClientRect().width - pages.clientWidth)
      }),
    )
    .toBeLessThan(2)
})

let countedSystems = 0

When("I count the preview's systems", async ({ page }) => {
  await expect(page.locator('.preview-page')).toHaveCount(1)
  await expect.poll(() => systemLabels(page).count()).toBeGreaterThan(0)
  countedSystems = await systemLabels(page).count()
})

When('the window narrows to {int} pixels', async ({ page }, width: number) => {
  await page.setViewportSize({ width, height: 900 })
})

Then('the preview shows more systems than it counted', async ({ page }) => {
  await expect
    .poll(() => systemLabels(page).count())
    .toBeGreaterThan(countedSystems)
})

Then('the page view toggle reads {string}', async ({ page }, label: string) => {
  await expect(page.getByTestId('page-view-toggle')).toHaveText(label)
})

Then('only the score area can scroll', async ({ page }) => {
  const score = page.locator('.preview-pages--max')
  await expect(score.locator('.preview-page')).toHaveCount(1)

  // Browser-driven reveals can scroll overflow:hidden ancestors. Try that
  // same programmatic scroll on the pane containing the floating controls.
  const scroll = await score.evaluate((pages) => {
    const pane = pages.closest<HTMLElement>('.pane--preview')
    if (!pane) throw new Error('Preview pane is missing')
    pages.scrollTop = pages.scrollHeight
    const scoreOffset = pages.scrollTop
    pane.scrollTop = pane.scrollHeight
    pages.scrollTop = 0
    return {
      scoreOffset,
      paneOffset: pane.scrollTop,
      scoreTop: pages.scrollTop,
    }
  })

  expect(scroll.scoreOffset).toBeGreaterThan(0)
  expect(scroll.paneOffset).toBe(0)
  expect(scroll.scoreTop).toBe(0)
})

/** Before the preview knew the width a toggle gives, a new layout could
 * only be asked for once the editor's slide (`.pane--collapsible`'s
 * transition) ended and the width then held still (`useElementWidth`'s
 * settle). Asking or showing it sooner proves it no longer waits. Timing
 * when the pages finish drawing instead would depend on the machine. */
const SLIDE_THEN_SETTLE_MS = 250 + 150

interface LayoutWidthEvent {
  /** Milliseconds since the toggle was clicked. */
  sinceClickMs: number
  /** The width a layout was asked for, or shown at (the page's viewBox). */
  widthPx: number
}

declare global {
  interface Window {
    layoutWidthEvents?: LayoutWidthEvent[]
  }
}

/** Waits until the max-view page is laid out for the pages area's width:
 * its viewBox, not its on-screen size, which CSS scales to fill the area
 * while an older layout is still showing. */
async function expectLaidOutForPagesWidth(page: Page): Promise<void> {
  await expect
    .poll(() =>
      page.evaluate(() => {
        const pagesWidth =
          document.querySelector('.preview-pages--max')?.clientWidth ?? 0
        const viewBox = document
          .querySelector('.preview-pages--max .preview-page svg')
          ?.getAttribute('viewBox')
        return Math.abs(Number(viewBox?.split(' ')[2]) - pagesWidth)
      }),
    )
    .toBeLessThan(2)
}

When(
  "I hide the editor and watch the preview's layout width",
  async ({ page }) => {
    // Switching to max view drops the A4 padding; let that width settle
    // first, or the toggle starts from the padded width.
    await expectLaidOutForPagesWidth(page)
    const toggle = page.getByRole('button', { name: 'Hide editor' })
    await toggle.evaluate((button) => {
      const events: LayoutWidthEvent[] = []
      window.layoutWidthEvents = events
      let clickedAt: number | null = null
      const since = () => performance.now() - (clickedAt ?? 0)
      const post = Worker.prototype.postMessage
      Worker.prototype.postMessage = function (
        this: Worker,
        message: unknown,
        options?: Transferable[] | StructuredSerializeOptions,
      ) {
        const layout = (
          message as { pageLayout?: { val?: { widthPx?: number } } }
        )?.pageLayout?.val?.widthPx
        if (clickedAt !== null && layout !== undefined) {
          events.push({ sinceClickMs: since(), widthPx: layout })
        }
        Reflect.apply(post, this, [message, options])
      }
      button.addEventListener(
        'click',
        () => {
          clickedAt = performance.now()
          const sample = () => {
            const viewBox = document
              .querySelector('.preview-pages--max .preview-page svg')
              ?.getAttribute('viewBox')
            events.push({
              sinceClickMs: since(),
              widthPx: Number(viewBox?.split(' ')[2]),
            })
            if (since() < 1500) requestAnimationFrame(sample)
          }
          sample()
        },
        { capture: true, once: true },
      )
    })
    await toggle.click()
  },
)

Then(
  'the preview is laid out for its new width before the editor finishes sliding away',
  async ({ page }) => {
    await expectLaidOutForPagesWidth(page)
    const finalWidth = await page
      .locator('.preview-pages--max')
      .evaluate((element) => element.clientWidth)
    const events = await page.evaluate(() => window.layoutWidthEvents ?? [])
    const firstAtFinalWidth = events
      .filter((event) => Math.abs(event.widthPx - finalWidth) < 2)
      .map((event) => event.sinceClickMs)
      .sort((a, b) => a - b)[0]
    expect(firstAtFinalWidth).toBeLessThan(SLIDE_THEN_SETTLE_MS)
  },
)
