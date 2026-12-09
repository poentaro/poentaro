import { expect } from '@playwright/test'
import { gotoShareUrl } from '../../shareUrlHelper'
import { Given, Then, When } from './fixtures'

const SHARED_SOURCE = [
  'metadata { title "Shared Mobile Test" },',
  '',
  'parts ["Melody": notes],',
  '',
  'score """',
  '    (time=4/4 key=C4 bpm=120)',
  '    1 2 3 4',
  '    """,',
].join('\n')

Given('local storage is cleared on a mobile viewport', async ({ page }) => {
  // The original spec set the viewport via `test.use({ viewport })`, which
  // isn't allowed at module scope in a playwright-bdd step file — set it
  // directly instead, before the app's first navigation.
  await page.setViewportSize({ width: 375, height: 700 })
  await page.addInitScript(() => {
    localStorage.clear()
  })
})

When(
  'I open the share URL for {string} on the mobile viewport',
  async ({ page }, filename: string) => {
    await gotoShareUrl(page, filename, SHARED_SOURCE)
  },
)

Then(
  'the shared preview banner is visible, as seen in shared preview mobile',
  async ({ page }) => {
    await expect(page.locator('.shared-preview-banner')).toBeVisible()
  },
)

Then('the app header fits on one row', async ({ page }) => {
  const header = page.locator('.app-header')
  const { scrollWidth, clientWidth, height } = await header.evaluate((el) => ({
    scrollWidth: el.scrollWidth,
    clientWidth: el.clientWidth,
    height: el.getBoundingClientRect().height,
  }))
  // The file switcher shrinks before anything else, so the banner's actions
  // fit a 375px viewport without wrapping or scrolling.
  expect(scrollWidth).toBeLessThanOrEqual(clientWidth)
  expect(height).toBeLessThan(60)
})
