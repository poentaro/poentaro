import { expect } from '@playwright/test'
import { Then, When } from './fixtures'

When('I open the {string} dialog', async ({ page }, label: string) => {
  const button = page.getByRole('button', { name: label, exact: true })
  await expect(button).toBeEnabled({ timeout: 10_000 })
  await button.click()
  await expect(page.getByRole('dialog')).toBeVisible()
})

When('I start recording', async ({ page }) => {
  await page.getByRole('dialog').getByRole('button', { name: 'Record' }).click()
})

When(
  'I tap Space {int} times after the count-in',
  async ({ page }, taps: number) => {
    const capture = page.getByRole('button', { name: 'Rhythm capture' })
    await expect(capture).toBeFocused()
    const status = page.getByRole('dialog').getByRole('status')
    // A tap only counts once the count-in has played, so keep tapping until
    // the dialog has counted enough of them.
    await expect(async () => {
      await capture.press('Space')
      await expect(status).toContainText(`· ${taps} taps`, { timeout: 300 })
    }).toPass({ timeout: 20_000, intervals: [250] })
  },
)

Then('the {word} rhythm preview is shown', async ({ page }, kind: string) => {
  const name = kind === 'written' ? 'Written rhythm' : 'Captured rhythm'
  await expect(
    page.getByRole('figure', { name }).locator('svg'),
  ).not.toHaveCount(0, { timeout: 10_000 })
})

When('I stop recording', async ({ page }) => {
  await page.getByRole('dialog').getByRole('button', { name: 'Stop' }).click()
})
