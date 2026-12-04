import { expect } from '@playwright/test'
import { Then, When } from './fixtures'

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

When('I type the pitch keys {string}', async ({ page }, keys: string) => {
  const dialog = page.getByRole('dialog')
  const presses = keys.split(' ')
  for (const [index, key] of presses.entries()) {
    await page.keyboard.press(key)
    if (index < presses.length - 1) {
      await expect(
        dialog.getByText(`Measure 1 · Event ${index + 2}`),
      ).toBeVisible()
    }
  }
})

When('I finish entering pitches', async ({ page }) => {
  const dialog = page.getByRole('dialog')
  await dialog.getByRole('button', { name: 'Done' }).click()
  await expect(dialog).toBeHidden()
})

Then(
  'the pitch keyboard rows are {string}, {string} and {string}',
  async ({ page }, top: string, home: string, bottom: string) => {
    const rows = page.getByRole('dialog').locator('.score-input-keyboard-keys')
    await expect(rows).toHaveCount(3)
    for (const [index, keys] of [top, home, bottom].entries()) {
      await expect(rows.nth(index).locator('kbd')).toHaveText(keys.split(' '))
    }
  },
)

Then(
  'the pitch key {string} previews {string}',
  async ({ page }, key: string, label: string) => {
    await expect(
      page.getByRole('dialog').getByRole('button', {
        name: `Preview ${label} (${key})`,
        exact: true,
      }),
    ).toBeVisible()
  },
)
