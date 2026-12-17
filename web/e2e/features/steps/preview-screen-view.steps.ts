import { expect, type Page } from '@playwright/test'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { previewTarget } from '../../previewTargets'
import { Given, Then, When } from './fixtures'

const MEASURE_COUNT = 80
const MEASURE = "    [S] 1_ 2_ 3_ 4_ 5_ 6_ 7_ 1'_"

const SOURCE = [
  'metadata { title "Screen View Test" },',
  '',
  'parts ["Soprano" [S]: notes],',
  '',
  'score """',
  '    bpm=120 key=C4 time=4/4 label="Opening"',
  ...Array.from({ length: MEASURE_COUNT }, (_, i) => [
    ...(i === MEASURE_COUNT / 2 ? ['    label="Closing"'] : []),
    MEASURE,
    '',
  ]).flat(),
  '    """,',
].join('\n')

/** `SOURCE`'s line holding measure `n` (1-based): six header lines, then
 * each measure followed by a blank line, with the second half's label line
 * before it. */
const measureLine = (n: number) =>
  7 + 2 * (n - 1) + (n > MEASURE_COUNT / 2 ? 1 : 0)

/** One part, so one part label per system. */
const systemLabels = (page: Page) =>
  previewTarget(page, 'part-label-click-target')

Given(
  'a score several A4 pages long is loaded for the Screen view',
  async ({ page }) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'screen-view.poentaro',
          userFiles: { 'screen-view.poentaro': src },
          bin: {},
          fileIds: { 'screen-view.poentaro': crypto.randomUUID() },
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

Given('the window is {int} pixels tall', async ({ page }, height: number) => {
  await page.setViewportSize({ width: 1280, height })
})

When(
  'I switch the preview to {string} view',
  async ({ page }, view: string) => {
    // A click that lands while the app is still settling can miss the
    // menu, so open it again until the option shows.
    await expect(async () => {
      await page.getByTestId('page-view-toggle').click()
      await page
        .getByTestId(`page-view-toggle-${view}`)
        .click({ timeout: 2_000 })
    }).toPass({ timeout: 15_000 })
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

const pagePosition = (page: Page) => page.getByTestId('page-turn-position')

Then('the preview shows page 1 of more than 1', async ({ page }) => {
  await expect(pagePosition(page)).toHaveText(/^1 \/ ([2-9]|\d\d+)$/)
  await expect(page.locator('.preview-page:not([hidden])')).toHaveCount(1)
})

Then('the preview shows page {int}', async ({ page }, n: number) => {
  await expect(pagePosition(page)).toHaveText(new RegExp(`^${n} / \\d+$`))
  await expect(page.locator('.preview-page:not([hidden])')).toHaveCount(1)
  await expect(page.locator('.preview-page').nth(n - 1)).toBeVisible()
})

// The page count can change as the caret's selection controls take room
// from the preview, so the last page is read afresh on every poll.
Then('the preview shows the last page', async ({ page }) => {
  await expect
    .poll(async () => {
      const count = await page.locator('.preview-page').count()
      return (await pagePosition(page).textContent()) === `${count} / ${count}`
    })
    .toBe(true)
  await expect(page.locator('.preview-page').last()).toBeVisible()
})

Then('the shown page fills the preview', async ({ page }) => {
  await expect
    .poll(() =>
      page
        .evaluate(() => {
          const pages = document.querySelector('.preview-pages--screen')
          const svg = document.querySelector('.preview-page:not([hidden]) svg')
          if (!pages || !svg) return Number.POSITIVE_INFINITY
          const box = svg.getBoundingClientRect()
          return Math.max(
            Math.abs(box.width - pages.clientWidth),
            Math.abs(box.height - pages.clientHeight),
          )
        })
        // A reload (Vite re-optimizing on a fresh server) ends this poll's
        // page; the next poll reads the reloaded one.
        .catch(() => Number.POSITIVE_INFINITY),
    )
    .toBeLessThan(3)
})

Then("the preview doesn't scroll", async ({ page }) => {
  const pages = page.locator('.preview-pages--screen')
  await expect
    .poll(() =>
      pages
        .evaluate((element) => getComputedStyle(element).overflowY)
        .catch(() => 'unknown'),
    )
    .toBe('hidden')
  // The page on show ends inside the preview, so nothing is cut off either.
  await expect
    .poll(() =>
      pages
        .evaluate((element) => {
          const svg = element.querySelector('.preview-page:not([hidden]) svg')
          if (!svg) return Number.POSITIVE_INFINITY
          return (
            svg.getBoundingClientRect().bottom -
            element.getBoundingClientRect().bottom
          )
        })
        .catch(() => Number.POSITIVE_INFINITY),
    )
    .toBeLessThanOrEqual(1)
})

When(
  'the window becomes {int} pixels tall',
  async ({ page }, height: number) => {
    await page.setViewportSize({ width: 1280, height })
  },
)

Then('the preview shows one continuous page', async ({ page }) => {
  await expect(
    page.locator('.preview-pages--screen-scroll .preview-page'),
  ).toHaveCount(1)
  await expect(page.getByTestId('page-turn-position')).toHaveCount(0)
})

/** Scroll view's pages are cuts of one sheet, so no gap shows between them. */
Then('the preview shows one continuous score', async ({ page }) => {
  const pages = page.locator('.preview-pages--screen-scroll .preview-page')
  await expect.poll(() => pages.count()).toBeGreaterThan(1)
  await expect(page.getByTestId('page-turn-position')).toHaveCount(0)
  const largestGap = await pages.evaluateAll((elements) => {
    const boxes = elements.map((element) => element.getBoundingClientRect())
    return Math.max(
      ...boxes
        .slice(1)
        .map((box, i) => Math.abs(box.top - (boxes[i]?.bottom ?? 0))),
    )
  })
  expect(largestGap).toBeLessThan(0.5)
})

const redrawnSystems = (page: Page) =>
  page.evaluate(() => [
    ...(window as unknown as { redrawnSystems: Set<number> }).redrawnSystems,
  ])

const markDrawnSystems = (page: Page) =>
  page.evaluate(() => {
    const redrawn = new Set<number>()
    document.querySelectorAll('.preview-page').forEach((element, index) => {
      new MutationObserver(() => redrawn.add(index)).observe(element, {
        childList: true,
        characterData: true,
        subtree: true,
      })
    })
    Object.assign(window, { redrawnSystems: redrawn })
  })

When('I mark every system the preview has drawn', async ({ page }) => {
  await expect
    .poll(() => page.locator('.preview-page').count())
    .toBeGreaterThan(1)
  // The preview draws once before the fonts load, then lays every system out
  // again with real text widths, shortly after the banner goes.
  await waitForAssetLoadingBannerGone(page)
  await expect(async () => {
    await markDrawnSystems(page)
    await page.waitForTimeout(1_000)
    expect(await redrawnSystems(page)).toEqual([])
  }).toPass({ timeout: 15_000 })
})

When('I change the first measure in the editor', async ({ page }) => {
  await page.evaluate((lineNumber) => {
    const model = window.monaco?.editor.getEditors()[0]?.getModel()
    const line = model?.getLineContent(lineNumber) ?? ''
    const column = line.indexOf('1') + 1
    model?.pushEditOperations(
      [],
      [
        {
          range: {
            startLineNumber: lineNumber,
            endLineNumber: lineNumber,
            startColumn: column,
            endColumn: column + 1,
          },
          text: '7',
        },
      ],
      () => null,
    )
  }, measureLine(1))
})

Then('only the first system is redrawn', async ({ page }) => {
  await expect.poll(() => redrawnSystems(page)).toEqual([0])
})

Then('every page shows', async ({ page }) => {
  await expect(page.locator('.preview-page[hidden]')).toHaveCount(0)
  await expect(page.getByTestId('page-turn-position')).toHaveCount(0)
})

When('I press the {string} button', async ({ page }, testId: string) => {
  await page.getByTestId(testId).click()
})

Then('the {string} button is disabled', async ({ page }, testId: string) => {
  await expect(page.getByTestId(testId)).toBeDisabled()
})

When('I press {string} outside the editor', async ({ page }, key: string) => {
  await page.locator('.preview-pages').click({ position: { x: 4, y: 4 } })
  await page.keyboard.press(key)
})

When(
  'I press {string} on the focused control',
  async ({ page }, key: string) => {
    await page.keyboard.press(key)
  },
)

When('I open the page picker', async ({ page }) => {
  await page.getByTestId('page-turn-picker').click()
})

Then(
  'the page picker lists page {int} as {string}',
  async ({ page }, n: number, caption: string) => {
    await expect(page.getByTestId(`page-picker-page-${n}`)).toContainText(
      caption,
    )
  },
)

When('I pick page {int} from the page picker', async ({ page }, n: number) => {
  await page.getByTestId(`page-picker-page-${n}`).click()
})

const putCaretOnMeasure = (page: Page, n: number) =>
  page.evaluate((lineNumber) => {
    const editor = window.monaco?.editor.getEditors()[0]
    editor?.focus()
    editor?.setPosition({ lineNumber, column: 9 })
  }, measureLine(n))

When("I put the editor's caret in the first measure", async ({ page }) => {
  await putCaretOnMeasure(page, 1)
})

When("I put the editor's caret in the last measure", async ({ page }) => {
  await putCaretOnMeasure(page, MEASURE_COUNT)
})

When('I press {string} in the editor', async ({ page }, key: string) => {
  await page.keyboard.press(key)
})

let countedSystems = 0

When("I count the preview's systems", async ({ page }) => {
  await expect(pagePosition(page)).toBeVisible()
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

let countedPages = 0

When("I count the preview's pages", async ({ page }) => {
  await expect(pagePosition(page)).toBeVisible()
  countedPages = await page.locator('.preview-page').count()
})

When(
  'the window shortens to {int} pixels',
  async ({ page }, height: number) => {
    await page.setViewportSize({ width: 1280, height })
  },
)

Then('the preview shows more pages than it counted', async ({ page }) => {
  await expect
    .poll(() => page.locator('.preview-page').count())
    .toBeGreaterThan(countedPages)
})

Then('the page view toggle reads {string}', async ({ page }, label: string) => {
  await expect(page.getByTestId('page-view-toggle')).toHaveText(label)
})

Then("the preview pane itself can't scroll", async ({ page }) => {
  await expect(pagePosition(page)).toBeVisible()
  // Browser-driven reveals can scroll overflow:hidden ancestors. Try that
  // same programmatic scroll on the pane containing the floating controls.
  const paneOffset = await page
    .locator('.preview-pages--screen')
    .evaluate((pages) => {
      const pane = pages.closest<HTMLElement>('.pane--preview')
      if (!pane) throw new Error('Preview pane is missing')
      pane.scrollTop = pane.scrollHeight
      return pane.scrollTop
    })
  expect(paneOffset).toBe(0)
})

When(
  'I click {string} in the preview toolbar',
  async ({ page }, name: string) => {
    await page
      .getByRole('toolbar', { name: 'Preview', exact: true })
      .getByRole('button', { name, exact: true })
      .click()
  },
)

Then('the preview shows fewer pages than it counted', async ({ page }) => {
  await expect
    .poll(() => page.locator('.preview-page').count())
    .toBeLessThan(countedPages)
})

Then('I can scroll to the bottom of the preview', async ({ page }) => {
  const pages = page.locator('.preview-pages')
  await expect
    .poll(() =>
      pages.evaluate((element) => {
        element.scrollTop = element.scrollHeight
        return element.scrollTop
      }),
    )
    .toBeGreaterThan(0)
})
