import { expect } from '@playwright/test'
import { Given, Then, When } from './fixtures'
import {
  seedSyncedCloudFile,
  syncedShareButtonState as state,
} from './synced-share-button-state'

const SOURCE = [
  'metadata { title "Concert score" },',
  'parts ["Melody" [M]: notes],',
  'sequence [Introduction, Finale, Introduction],',
  'score """',
  '    label="Introduction"',
  '    [M] 1 2 3 4',
  '',
  '    label="Finale"',
  '    [M] 4 3 2 1',
  '    """,',
].join('\n')

function viewer() {
  if (!state.viewerPage) throw new Error('The synced viewer has not opened')
  return state.viewerPage
}

Given(
  'the file store is seeded with a synced score with section navigation',
  async ({ page }) => {
    await seedSyncedCloudFile(
      page,
      'A concert score with a long filename',
      SOURCE,
    )
  },
)

Then(
  'the synced viewer header keeps its banner and desktop score controls visible',
  async () => {
    const page = viewer()
    await page.setViewportSize({ width: 820, height: 800 })
    const header = page.getByRole('banner')
    await expect(
      header.getByRole('toolbar', { name: 'Sequence' }).getByRole('button'),
    ).toHaveCount(3)
    await expect(header.getByRole('button', { name: /^Preset:/ })).toBeVisible()
    await expect(header.getByRole('button', { name: 'Parts' })).toBeVisible()
    for (const name of ['Import to my scores', 'Discard']) {
      await expect(
        header.getByRole('button', { name, exact: true }),
      ).toBeInViewport({ ratio: 1 })
    }
  },
)

When('the synced viewer switches to a 390px viewport', async () => {
  await viewer().setViewportSize({ width: 390, height: 844 })
})

Then(
  'the synced viewer header fits its actions above the mobile score controls',
  async () => {
    const page = viewer()
    const header = page.getByRole('banner')
    await expect(
      header.getByRole('img', { name: 'Synced score' }),
    ).toBeVisible()
    await expect(
      header.getByText(/A concert score with a long filename/),
    ).toBeVisible()
    const scoreControls = header.locator('.app-header-score')
    await expect(scoreControls.getByRole('button')).toHaveCount(3)
    const secondRow = await scoreControls.boundingBox()
    if (!secondRow) throw new Error('Score controls did not render')
    for (const name of [
      'Import to my scores',
      'Discard',
      'Export',
      'Sign in',
    ]) {
      const button = header.getByRole('button', { name, exact: true })
      await expect(button).toBeInViewport({ ratio: 1 })
      const bounds = await button.boundingBox()
      if (!bounds) throw new Error(`${name} did not render`)
      expect(bounds.y + bounds.height).toBeLessThanOrEqual(secondRow.y)
    }
    expect(await header.evaluate((el) => el.scrollWidth)).toBe(390)
    await expect(page.locator('.pane-divider')).toHaveCount(0)
  },
)
