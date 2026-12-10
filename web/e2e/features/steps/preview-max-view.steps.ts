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

/** The editor pane's slide, `transition` on `.pane--collapsible`. */
const EDITOR_SLIDE_MS = 250

interface LayoutWidthSample {
  /** Milliseconds since the toggle was clicked. */
  sinceClickMs: number
  /** The width the max-view page was laid out for (its viewBox width). */
  widthPx: number
}

declare global {
  interface Window {
    layoutWidthSamples?: LayoutWidthSample[]
  }
}

When(
  "I hide the editor and watch the preview's layout width",
  async ({ page }) => {
    const toggle = page.getByRole('button', { name: 'Hide editor' })
    await toggle.evaluate((button) => {
      window.layoutWidthSamples = []
      button.addEventListener(
        'click',
        () => {
          const clickedAt = performance.now()
          const sample = () => {
            const viewBox = document
              .querySelector('.preview-pages--max .preview-page svg')
              ?.getAttribute('viewBox')
            window.layoutWidthSamples?.push({
              sinceClickMs: performance.now() - clickedAt,
              widthPx: Number(viewBox?.split(' ')[2]),
            })
            if (performance.now() - clickedAt < 1500) {
              requestAnimationFrame(sample)
            }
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
    const pages = page.locator('.preview-pages--max')
    // Settled: the page is laid out for the preview's final width.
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
    const finalWidth = await pages.evaluate((element) => element.clientWidth)
    const samples = await page.evaluate(() => window.layoutWidthSamples ?? [])
    const firstAtFinalWidth = samples.find(
      (sample) => Math.abs(sample.widthPx - finalWidth) < 2,
    )
    expect(firstAtFinalWidth?.sinceClickMs).toBeLessThan(EDITOR_SLIDE_MS)
  },
)
