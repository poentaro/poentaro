import { expect, type Locator } from '@playwright/test'
import { Then, When } from './fixtures'
import { sharedViewerPage as viewer } from './synced-share-button-state'

When('the viewer resizes to a phone screen', async () => {
  await viewer().setViewportSize({ width: 390, height: 800 })
})

When(
  'the viewer resizes to a {int}-pixel-wide screen',
  async ({}, width: number) => {
    await viewer().setViewportSize({ width, height: 800 })
  },
)

Then(
  'the folder picker shows the full path {string}',
  async ({}, path: string) => {
    const label = viewer()
      .getByTestId('shared-folder-switcher')
      .locator('.file-switcher-trigger-label')
    await expect(label).toBeVisible()
    await expect(label).toHaveText(path)
    for (const segment of await label.locator(':scope > span').all()) {
      expect(
        await segment.evaluate((element) => element.scrollWidth),
      ).toBeLessThanOrEqual(
        await segment.evaluate((element) => element.clientWidth),
      )
    }
  },
)

Then(
  'the folder picker truncates the folder path but shows the full filename {string}',
  async ({}, name: string) => {
    const picker = viewer().getByTestId('shared-folder-switcher')
    const prefix = picker.locator('.file-switcher-folder-prefix')
    const filename = picker.locator('.file-switcher-file-name')
    await expect(filename).toBeVisible()
    await expect(filename).toHaveText(name)
    expect(
      await prefix.evaluate(
        (element) => element.scrollWidth > element.clientWidth,
      ),
    ).toBe(true)
    expect(
      await filename.evaluate(
        (element) => element.scrollWidth <= element.clientWidth,
      ),
    ).toBe(true)
  },
)

async function expectFullyInsideScreen(locator: Locator) {
  await expect(locator).toBeVisible()
  const box = await locator.boundingBox()
  const width = viewer().viewportSize()?.width ?? 0
  expect(box).not.toBeNull()
  expect(box?.x ?? -1).toBeGreaterThanOrEqual(0)
  expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(width)
}

Then("the viewer's export button is fully inside the screen", async () => {
  await expectFullyInsideScreen(
    viewer().getByRole('button', { name: 'Export', exact: true }),
  )
})

Then("the viewer's folder picker is first in the top toolbar", async () => {
  const toolbar = viewer().locator('header.app-header')
  const picker = toolbar
    .getByTestId('shared-folder-switcher')
    .getByRole('button')
  await expect(picker).toBeVisible()
  const pickerBox = await picker.boundingBox()
  const bannerBox = await toolbar
    .locator('.shared-preview-banner')
    .boundingBox()
  const exportBox = await toolbar
    .getByRole('button', { name: 'Export', exact: true })
    .boundingBox()
  if (!pickerBox || !bannerBox || !exportBox)
    throw new Error('Viewer toolbar did not render')
  expect(pickerBox.x + pickerBox.width).toBeLessThan(
    Math.min(bannerBox.x, exportBox.x),
  )
})

Then("the viewer's folder picker is fully inside the screen", async () => {
  await expectFullyInsideScreen(viewer().getByTestId('shared-folder-switcher'))
})

Then(
  "the viewer's import button is fully inside the screen before Export",
  async () => {
    const importButton = viewer().getByRole('button', { name: 'Import a copy' })
    await expectFullyInsideScreen(importButton)
    const importBox = await importButton.boundingBox()
    const exportBox = await viewer()
      .getByRole('button', { name: 'Export', exact: true })
      .boundingBox()
    if (!importBox || !exportBox)
      throw new Error('Viewer header actions did not render')
    expect(importBox.x + importBox.width).toBeLessThan(exportBox.x)
  },
)

Then('the viewer has a compact GitHub commit link', async () => {
  const link = viewer().getByRole('link', { name: /^View deployed commit/ })
  await expectFullyInsideScreen(link)
  await expect(link).toHaveAttribute(
    'href',
    /^https:\/\/github\.com\/poentaro\/poentaro\/commit\//,
  )
  const box = await link.boundingBox()
  if (!box) throw new Error('Commit link did not render')
  expect(box.width).toBeCloseTo(box.height, 0)
})
