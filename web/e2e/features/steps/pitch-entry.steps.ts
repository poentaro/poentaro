import { expect } from '@playwright/test'
import { When } from './fixtures'

When('I start entering pitches', async ({ page }) => {
  const dialog = page.getByRole('dialog')
  await dialog.getByRole('button', { name: 'Start' }).click()
  await expect(dialog.getByText('Measure 1 · Event 1')).toBeVisible()
})

When(
  'I press {string} while entering pitches',
  async ({ page }, key: string) => {
    await page.keyboard.press(key)
    await expect(
      page.getByRole('dialog').getByText('Measure 1 · Event 2'),
    ).toBeVisible()
  },
)

When('I finish entering pitches', async ({ page }) => {
  const dialog = page.getByRole('dialog')
  await dialog.getByRole('button', { name: 'Done' }).click()
  await expect(dialog).toBeHidden()
})
