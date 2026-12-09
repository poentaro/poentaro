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
    await page.setViewportSize({ width: 1280, height: 800 })
    const header = page.getByRole('banner')
    const toolbar = page.getByRole('toolbar', { name: 'Preview', exact: true })
    await expect(
      toolbar.getByRole('toolbar', { name: 'Sequence' }).getByRole('button'),
    ).toHaveCount(3)
    await expect(
      toolbar.getByRole('button', { name: /^Preset:/ }),
    ).toBeVisible()
    await expect(toolbar.getByRole('button', { name: 'Parts' })).toBeVisible()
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

Then('the synced viewer header and toolbar each fit on one row', async () => {
  const page = viewer()
  const header = page.getByRole('banner')
  await expect(
    header.getByText(/A concert score with a long filename/),
  ).toBeVisible()
  const toolbar = page.getByRole('toolbar', { name: 'Preview', exact: true })
  expect(await toolbar.evaluate((el) => el.scrollWidth)).toBe(
    page.viewportSize()?.width,
  )
  for (const name of ['Import to my scores', 'Discard', 'Export', 'Sign in']) {
    const button = header.getByRole('button', { name, exact: true })
    await expect(button).toBeInViewport({ ratio: 1 })
  }
  expect(await header.evaluate((el) => el.scrollWidth)).toBe(
    page.viewportSize()?.width,
  )
  await expect(page.locator('.pane-divider')).toHaveCount(0)
})

When('the synced viewer narrows to an 820px desktop viewport', async () => {
  await viewer().setViewportSize({ width: 820, height: 800 })
})

Then('the synced viewer uses the compact sequence picker', async () => {
  await expect(
    viewer().getByRole('banner').getByRole('img', { name: 'Synced score' }),
  ).toBeVisible()
  const toolbar = viewer().getByRole('toolbar', {
    name: 'Preview',
    exact: true,
  })
  const sequence = toolbar.getByRole('button', {
    name: 'Sequence',
    exact: true,
  })
  await expect(sequence).toBeVisible()
  await sequence.click()
  await expect(
    viewer()
      .getByRole('dialog', { name: 'Sequence' })
      .getByRole('menuitem', { name: 'Finale' }),
  ).toBeVisible()
  await viewer().mouse.click(5, 5)
})
