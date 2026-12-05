import { expect, type Page } from '@playwright/test'
import { tagSelector } from '../../../src/dataAttributes'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { Given, Then, When } from './fixtures'

const FILE = 'sequence-section-overrides-test.poentaro'

const SOURCE = [
  'parts ["Melody" [M]: notes],',
  '',
  'sequence [',
  '    Verse,',
  '    Chorus,',
  '    Verse,',
  '    Chorus SET { annotation "Key change", label "Last chorus", key: + 2 },',
  '],',
  '',
  'score """',
  '    time=4/4 key=C4 bpm=120 label="Verse"',
  '    [M] 1 2 3 4',
  '',
  '    label="Chorus" annotation="Softly"',
  '    [M] 5 6 7 1',
  '    """,',
].join('\n')

function previewTexts(page: Page, text: string) {
  return page.locator('.preview-page text', { hasText: text })
}

Given(
  'a score whose {string} annotation is {string} and whose sequence ends with {string}',
  async ({ page }, _label: string, _annotation: string, _entry: string) => {
    await page.addInitScript(
      ({ file, source }) => {
        localStorage.setItem(
          'poentaro:files:v1',
          JSON.stringify({
            active: file,
            userFiles: { [file]: source },
            bin: {},
            fileIds: { [file]: crypto.randomUUID() },
          }),
        )
      },
      { file: FILE, source: SOURCE },
    )
  },
)

When('the app loads the section-overrides score', async ({ page }) => {
  await page.goto('/')
  await waitForAssetLoadingBannerGone(page)
  await expect(
    page.getByRole('button', { name: 'Score order: Expanded' }),
  ).toBeVisible({ timeout: 15_000 })
  // Expanded order lays out each of the four occurrences.
  await expect(page.locator(tagSelector('measure', { index: 0 }))).toHaveCount(
    2,
    { timeout: 30_000 },
  )
})

When(
  'I switch the section-overrides preview to Written order',
  async ({ page }) => {
    await page.getByRole('button', { name: 'Score order: Expanded' }).click()
    await page.getByRole('menuitem', { name: 'Written', exact: true }).click()
    await expect(
      page.locator(tagSelector('measure', { index: 0 })),
    ).toHaveCount(1)
  },
)

Then(
  'the preview shows the text {string} once',
  async ({ page }, text: string) => {
    await expect(previewTexts(page, text)).toHaveCount(1)
  },
)

Then('the preview shows no text {string}', async ({ page }, text: string) => {
  await expect(previewTexts(page, text)).toHaveCount(0)
})
