import { expect } from '@playwright/test'
import { BeforeScenario, Given, Then, When } from './fixtures'

let recordedHistoryLength = 0

BeforeScenario(() => {
  recordedHistoryLength = 0
})

When('I go back in the browser', async ({ page }) => {
  await page.goBack()
})

When('I go forward in the browser', async ({ page }) => {
  await page.goForward()
})

Given('I record the browser history length', async ({ page }) => {
  recordedHistoryLength = await page.evaluate(() => window.history.length)
})

Then('the browser history length is unchanged', async ({ page }) => {
  await expect
    .poll(() => page.evaluate(() => window.history.length))
    .toBe(recordedHistoryLength)
})
