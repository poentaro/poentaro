import { expect } from '@playwright/test'
import { Given, Then, When } from './fixtures'

Given(
  'delayed asset loading routes for soundfont, fonts, and wasm',
  async ({ page }) => {
    for (const pattern of ['**/*.sf2', '**/*.otf', '**/*.ttf', '**/*.wasm']) {
      await page.route(pattern, async (route) => {
        await new Promise((resolve) => setTimeout(resolve, 3_000))
        await route.fallback()
      })
    }
  },
)

When('the app loads with delayed asset routes', async ({ page }) => {
  await page.goto('/')
})

Then('one combined asset progress bar is visible', async ({ page }) => {
  await expect(
    page.getByRole('progressbar', { name: 'Loading assets' }),
  ).toHaveCount(1)
  await expect(
    page.getByTestId('asset-loading-banner').getByRole('progressbar'),
  ).toHaveCount(1)
})

Then(
  'the asset loading banner disappears once all assets finish loading',
  async ({ page }) => {
    await expect(page.getByTestId('asset-loading-banner')).toHaveCount(0, {
      timeout: 20_000,
    })
  },
)

Then('the Monaco editor view-lines become visible', async ({ page }) => {
  await page.waitForSelector('.monaco-editor .view-lines', { timeout: 15_000 })
})

Given('the soundfont asset route is aborted', async ({ page }) => {
  await page.route('**/*.sf2', (route) => route.abort())
})

When('the app loads with the soundfont route aborted', async ({ page }) => {
  await page.goto('/')
})

Then(
  'the combined asset banner identifies the soundfont error',
  async ({ page }) => {
    await expect(
      page.getByRole('alert').filter({ hasText: 'Soundfont (choir audio)' }),
    ).toBeVisible({ timeout: 15_000 })
    await expect(
      page.getByTestId('asset-loading-banner').getByRole('progressbar'),
    ).toHaveCount(1)
  },
)
