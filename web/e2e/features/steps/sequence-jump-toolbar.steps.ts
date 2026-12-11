import { expect, type Page } from '@playwright/test'
import {
  pickScoreNavigationEntry,
  scoreNavigationLabels,
  scoreNavigationTrigger,
} from '../../scoreNavigationHelpers'
import { Given, Then, When } from './fixtures'

/**
 * Source with a `sequence [...]` section that replays "B" twice
 * (`A, B, B`), so the resolved playback order (A, B, B) diverges from
 * written order (A, B).
 */
const source = [
  'metadata { title "test" },',
  '',
  'parts ["M": notes],',
  '',
  'sequence ["A", "B", "B"],',
  '',
  'score """',
  '    time=4/4 key=C4 bpm=120 label="A"',
  '    1 2 3 4',
  '',
  '    label="B"',
  "    5 6 7 1'",
  '    """,',
].join('\n')

Given(
  'a source with a repeating sequence {string} is loaded',
  async ({ page }, _sequence: string) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'sequence-test.poentaro',
          userFiles: { 'sequence-test.poentaro': src },
          bin: {},
          fileIds: { 'sequence-test.poentaro': crypto.randomUUID() },
        }),
      )
    }, source)

    await page.goto('/')

    await page.waitForSelector('[data-testid="play-measure-button"]', {
      timeout: 15_000,
    })
    // The Sequence picker appears once the worker returns resolved sequence
    // entries, which lands slightly after the play button.
    await expect(scoreNavigationTrigger(page)).toBeVisible({
      timeout: 15_000,
    })
  },
)

Then(
  'the sequence toolbar shows buttons {string} in order',
  async ({ page }, labels: string) => {
    await expect(
      page.getByRole('button', { name: /^Sections(:|$)/ }),
    ).toHaveCount(0)
    const expected = labels.split(',').map((label) => label.trim())
    expect(await scoreNavigationLabels(page)).toEqual(expected)
  },
)

Then('the play-from-current-measure button is disabled', async ({ page }) => {
  await page
    .getByRole('button', { name: 'Play', exact: true })
    .click({ timeout: 30_000 })
  await expect(
    page.getByRole('menuitem', { name: /^Play from current measure/ }),
  ).toBeDisabled()
  await page.keyboard.press('Escape')
})

When(
  'I click the sequence toolbar button at index {int}',
  async ({ page }, index: number) => {
    await pickScoreNavigationEntry(page, index)
  },
)

Then('the Play menu offers {string}', async ({ page }, label: string) => {
  await page
    .getByRole('button', { name: 'Play', exact: true })
    .click({ timeout: 30_000 })
  await expect(page.getByRole('menuitem', { name: label })).toBeEnabled()
  if (await page.getByRole('dialog', { name: 'Play' }).isVisible()) {
    await page.mouse.click(5, 5)
  } else {
    await page.keyboard.press('Escape')
  }
})

// The two "B" entries (indices 1 and 2) both map to the same written measure
// (index 1), since `sequence [...]` just replays that span twice. Picking one
// must check only that specific occurrence, proving selection is keyed by
// sequence position, not by label or by measure range.
async function sequenceEntryChecked(page: Page, index: number) {
  await scoreNavigationTrigger(page).click()
  const checked = await page
    .getByRole('menuitemcheckbox')
    .nth(index)
    .getAttribute('aria-checked')
  await page.keyboard.press('Escape')
  return checked === 'true'
}

Then(
  'sequence entry {int} is checked in the Sequence menu',
  async ({ page }, index: number) => {
    expect(await sequenceEntryChecked(page, index)).toBe(true)
  },
)

Then(
  'sequence entry {int} is not checked in the Sequence menu',
  async ({ page }, index: number) => {
    expect(await sequenceEntryChecked(page, index)).toBe(false)
  },
)

When(
  'I open the Sequence drawer and select the last entry',
  async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await page.getByRole('button', { name: 'Sequence', exact: true }).click()
    await page
      .getByRole('dialog', { name: 'Sequence' })
      .getByRole('menuitem', { name: /^B/ })
      .last()
      .click()
  },
)

Then('the sequence trigger shows {string}', async ({ page }, label: string) => {
  await expect(scoreNavigationTrigger(page)).toHaveAccessibleName(
    `Sequence: ${label}`,
  )
})

When('I use the Sequence checkboxes on {word}', async ({ page }, layout) => {
  if (layout === 'mobile') {
    await page.setViewportSize({ width: 390, height: 844 })
  }
  const trigger = page.getByRole('button', { name: /^Sequence/ })
  await trigger.click()
  const firstB = page.getByRole('menuitem', { name: /^B/ }).first()
  const firstBCheckbox = page
    .getByRole('menuitemcheckbox', { name: /^Include B/ })
    .first()
  const lastB = page
    .getByRole('menuitemcheckbox', { name: /^Include B/ })
    .last()
  const firstA = page.getByRole('menuitemcheckbox', { name: 'Include A' })
  await firstA.click()
  await lastB.click()
  await expect(firstA).toHaveAttribute('aria-checked', 'true')
  await firstB.click()

  await trigger.click()
  await expect(firstA).toHaveAttribute('aria-checked', 'false')
  await expect(lastB).toHaveAttribute('aria-checked', 'false')
  await expect(firstBCheckbox).toHaveAttribute('aria-checked', 'true')
  await firstBCheckbox.click()
  await firstA.click()
  await lastB.click()
  await lastB.click()
  await expect(lastB).toHaveAttribute('aria-checked', 'false')
  await lastB.click()
})

Then(
  'the Sequence picker keeps only the first and last entries checked',
  async ({ page }) => {
    const checkboxes = page.getByRole('menuitemcheckbox', { name: /^Include / })
    await expect(checkboxes.nth(0)).toHaveAttribute('aria-checked', 'true')
    await expect(checkboxes.nth(1)).toHaveAttribute('aria-checked', 'false')
    await expect(checkboxes.nth(2)).toHaveAttribute('aria-checked', 'true')
  },
)
