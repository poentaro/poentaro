import { expect, type Page } from '@playwright/test'
import { Then, When } from './fixtures'

function writtenPartLine(page: Page, line: number) {
  return page.getByTestId('part-focus-editor').getByRole('textbox', {
    name: `Written line ${line}`,
    exact: true,
  })
}

Then(
  'written part line {int} is {string}',
  async ({ page }, line: number, text: string) => {
    await expect(writtenPartLine(page, line)).toHaveValue(text)
  },
)

When(
  'I replace written part line {int} with:',
  async ({ page }, line: number, text: string) => {
    await writtenPartLine(page, line).fill(text)
  },
)
