import { expect } from '@playwright/test'
import { variantSelector } from '../../../src/dataAttributes'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { Given, Then } from './fixtures'

// Both parts sing the same measure, so they share a row and its label. Chinese
// characters are wider than the width guessed before the fonts load.
const SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Soprano" [女高]: notes, "Alto" [女低]: notes],',
  '',
  'score """',
  '    [女高] 1 2 3 4',
  '    [女低] 1 2 3 4',
  '    """,',
].join('\n')

Given('a score with joined Chinese part labels is loaded', async ({ page }) => {
  await page.addInitScript((source) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'part-labels.poentaro',
        userFiles: { 'part-labels.poentaro': source },
        bin: {},
        fileIds: { 'part-labels.poentaro': 'part-labels-id-001' },
      }),
    )
  }, SOURCE)
  await page.goto('/')
  await waitForAssetLoadingBannerGone(page)
})

Then(
  'the part label {string} ends before the first bar line',
  async ({ page }, label: string) => {
    const pages = page.locator('.preview-pages')
    const labelText = pages.getByText(label, { exact: true })
    const barLine = pages.locator(`line${variantSelector('bar-line')}`).first()
    await expect
      .poll(async () => {
        const labelBox = await labelText.boundingBox()
        const barLineBox = await barLine.boundingBox()
        if (!labelBox || !barLineBox) return null
        return barLineBox.x - (labelBox.x + labelBox.width)
      })
      .toBeGreaterThan(0)
  },
)
