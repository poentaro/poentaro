import { expect } from '@playwright/test'
import { Then } from './fixtures'

Then(
  'the score shows the {string} marking',
  async ({ page }, label: string) => {
    await expect(
      page.locator('.preview-page').getByText(label, { exact: true }),
    ).toBeVisible()
  },
)

Then(
  'the score no longer shows the {string} marking',
  async ({ page }, label: string) => {
    await expect(
      page.locator('.preview-page').getByText(label, { exact: true }),
    ).toHaveCount(0)
  },
)
