import { expect } from '@playwright/test'
import { Then, When } from './fixtures'

When('I add {string} from the Marks menu', async ({ page }, label: string) => {
  await page.getByRole('button', { name: 'Marks', exact: true }).click()
  await page.getByRole('menuitem', { name: label, exact: true }).click()
})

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
