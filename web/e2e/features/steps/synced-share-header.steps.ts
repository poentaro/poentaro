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
  'the synced viewer header shows matching actions and desktop score controls',
  async () => {
    const page = viewer()
    await page.setViewportSize({ width: 1280, height: 800 })
    const header = page.getByRole('banner')
    const toolbar = page.getByRole('toolbar', { name: 'Preview', exact: true })
    await expect(
      toolbar.getByRole('button', { name: /^Sequence(:|$)/ }),
    ).toBeVisible()
    await expect(
      toolbar.getByRole('button', { name: /^Preset:/ }),
    ).toBeVisible()
    await expect(toolbar.getByRole('button', { name: 'Parts' })).toBeVisible()
    const importButton = header.getByRole('button', { name: 'Import a copy' })
    const exportButton = header.getByRole('button', {
      name: 'Export',
      exact: true,
    })
    await expect(importButton.getByText('Import a copy')).toBeVisible()
    const properties = ['color', 'font-size', 'height', 'background-color']
    await expect
      .poll(() =>
        importButton.or(exportButton).evaluateAll((buttons, keys) => {
          const [first, second] = buttons
          if (buttons.length !== 2 || !first || !second)
            return ['waiting for both header actions']
          const firstStyle = getComputedStyle(first)
          const secondStyle = getComputedStyle(second)
          return keys.filter((key) => {
            const value = firstStyle.getPropertyValue(key)
            return !value || value !== secondStyle.getPropertyValue(key)
          })
        }, properties),
      )
      .toEqual([])
    const discardButton = header.getByRole('button', { name: 'Discard' })
    const [exportBounds, importBounds, discardBounds] = await Promise.all([
      exportButton.boundingBox(),
      importButton.boundingBox(),
      discardButton.boundingBox(),
    ])
    if (!exportBounds || !importBounds || !discardBounds) {
      throw new Error('The synced viewer actions did not render')
    }
    expect(exportBounds.x).toBeLessThan(importBounds.x)
    expect(importBounds.x).toBeLessThan(discardBounds.x)
    for (const name of ['Import a copy', 'Discard']) {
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
  for (const name of ['Import a copy', 'Discard', 'Export', 'Sign in']) {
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

Then('the viewer sees the import copy warning', async () => {
  const dialog = viewer().getByRole('alertdialog', {
    name: 'Import a copy of this score?',
  })
  await expect(dialog).toHaveAccessibleDescription(
    /Your copy won’t receive updates from the owner/,
  )
  await expect(
    dialog.getByRole('button', { name: 'Keep viewing' }),
  ).toBeFocused()
})

Then('the viewer is still viewing the synced score', async () => {
  const page = viewer()
  await expect(page.getByRole('alertdialog')).toHaveCount(0)
  await expect(page).toHaveURL(state.syncedShareLink ?? '')
  await expect(
    page.getByRole('banner').getByRole('button', { name: 'Import a copy' }),
  ).toBeFocused()
})
