import { expect, type Page } from '@playwright/test'
import { emulateTouchscreen, touchSwipe, touchTap } from '../../touchHelpers'
import { Given, Then, When } from './fixtures'

const sheet = (page: Page, name: string) => page.getByRole('dialog', { name })
const rows = (page: Page, name: string) =>
  sheet(page, name).locator('.responsive-menu-drawer-body')

/** Lets a fling end, and outlasts the pause the sheet requires between a
 * scroll and a drag. */
const SCROLL_SETTLE_MS = 600

/** The sheet ignores drags for the first half second after opening. */
async function waitUntilDraggable(page: Page, name: string) {
  await expect(sheet(page, name)).toBeVisible()
  await page.waitForTimeout(600)
}

async function swipeRows(
  page: Page,
  name: string,
  direction: 'up' | 'down',
  holdMs = 0,
) {
  const box = await rows(page, name).boundingBox()
  if (!box) throw new Error(`The ${name} sheet is not laid out.`)
  const x = box.x + box.width / 2
  const top = { x, y: box.y + 10 }
  const bottom = { x, y: box.y + box.height - 10 }
  if (direction === 'up') await touchSwipe(page, bottom, top, holdMs)
  else await touchSwipe(page, top, bottom, holdMs)
}

const scrollTop = (page: Page, name: string) =>
  rows(page, name).evaluate((element) => element.scrollTop)

Given('a touchscreen', async ({ page }) => {
  await emulateTouchscreen(page)
})

When('I open the Sections drawer', async ({ page }) => {
  await page.getByRole('button', { name: 'Sections', exact: true }).click()
  await waitUntilDraggable(page, 'Sections')
})

When(
  'I close the Sections drawer by pressing its Close button',
  async ({ page }) => {
    const close = sheet(page, 'Sections').getByRole('button', { name: 'Close' })
    await expect(close).toBeInViewport({ ratio: 1 })
    await close.click()
  },
)

When('I close the Sections drawer by tapping outside it', async ({ page }) => {
  await touchTap(page, { x: 180, y: 100 })
})

When(
  'I close the Sections drawer by swiping down on its rows',
  async ({ page }) => {
    await swipeRows(page, 'Sections', 'down')
  },
)

Then(
  'the Sections drawer is closed and no section is selected',
  async ({ page }) => {
    await expect(sheet(page, 'Sections')).toBeHidden()
    await expect(
      page.getByRole('button', { name: 'Sections', exact: true }),
    ).toBeVisible()
  },
)

When("I swipe up on the Export sheet's rows", async ({ page }) => {
  await waitUntilDraggable(page, 'Export')
  await swipeRows(page, 'Export', 'up')
})

Then("the Export sheet's rows are scrolled down", async ({ page }) => {
  await expect.poll(() => scrollTop(page, 'Export')).toBeGreaterThan(0)
  await page.waitForTimeout(SCROLL_SETTLE_MS)
})

When("I swipe down on the Export sheet's rows", async ({ page }) => {
  await swipeRows(page, 'Export', 'down')
})

Then(
  'the Export sheet is still open and its rows have scrolled back up',
  async ({ page }) => {
    // The rows reached the end on the way down, so any less is scrolled up.
    await expect
      .poll(() =>
        rows(page, 'Export').evaluate(
          (element) =>
            element.scrollHeight - element.clientHeight - element.scrollTop,
        ),
      )
      .toBeGreaterThan(20)
    await page.waitForTimeout(SCROLL_SETTLE_MS)
    await expect(sheet(page, 'Export')).toHaveAttribute('data-state', 'open')
  },
)

When("the Export sheet's rows are at the top", async ({ page }) => {
  await rows(page, 'Export').evaluate((element) => {
    element.scrollTop = 0
  })
})

When("I slowly drag the Export sheet's rows down", async ({ page }) => {
  await swipeRows(page, 'Export', 'down', 500)
})

Then('the Export sheet is closed', async ({ page }) => {
  await expect(sheet(page, 'Export')).toBeHidden()
})
