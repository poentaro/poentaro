import { expect, type Page } from '@playwright/test'
import { cloudFilePaths } from '../../cloudFileHelpers'
import { openBin } from '../../fileSwitcherHelpers'
import { currentSignedInEmail } from './cloud-account.steps'
import { Then, When } from './fixtures'

const permanentDeleteDialog = (page: Page) =>
  page.getByRole('dialog', { name: /^Permanently delete/ })

When(
  'I ask to permanently delete {string} from the bin',
  async ({ page }, key: string) => {
    await openBin(page)
    await page
      .getByRole('menuitem', { name: `Delete ${key} permanently` })
      .click()
    await expect(permanentDeleteDialog(page)).toBeVisible()
  },
)

When('I cancel the permanent delete dialog', async ({ page }) => {
  await permanentDeleteDialog(page)
    .getByRole('button', { name: 'Cancel' })
    .click()
  await expect(permanentDeleteDialog(page)).toHaveCount(0)
})

When('I confirm the permanent delete dialog', async ({ page }) => {
  await permanentDeleteDialog(page)
    .getByRole('button', { name: 'Delete permanently' })
    .click()
  await expect(permanentDeleteDialog(page)).toHaveCount(0)
})

Then(
  'the account no longer has the seeded file {string}',
  async ({}, path: string) => {
    await expect
      .poll(() => cloudFilePaths(currentSignedInEmail()))
      .not.toContain(path)
  },
)

Then('the open bin no longer lists {string}', async ({ page }, key: string) => {
  await expect(page.getByTestId('bin-modal')).toBeVisible()
  await expect(
    page.getByRole('menuitem', { name: `Restore ${key}` }),
  ).toHaveCount(0)
})
