import { expect } from '@playwright/test'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { partSetting, partsTrigger } from '../../partMenuHelpers'
import { Given, Then, When } from './fixtures'

const SOURCE = [
  'metadata { title "Mobile Workspace Test" },',
  '',
  'parts ["Melody" [M]: notes],',
  '',
  'score """',
  '    bpm=120 key=C4 time=4/4 label="Verse"',
  '    1 2 3 4',
  '    """,',
].join('\n')

Given('a seeded score and a mobile viewport', async ({ page }) => {
  // The original spec set this via `test.use({ viewport })`, which isn't
  // available from within a step body under playwright-bdd — set it directly
  // on the page instead, before the app's first navigation.
  await page.setViewportSize({ width: 375, height: 700 })

  await page.addInitScript((src) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'original.poentaro',
        userFiles: { 'original.poentaro': src },
        bin: {},
        fileIds: { 'original.poentaro': crypto.randomUUID() },
      }),
    )
  }, SOURCE)

  await page.goto('/')
  await page.waitForSelector('.preview-page', { timeout: 15_000 })
})

Then(
  'the editor pane is collapsed and the preview pane fills the mobile viewport',
  async ({ page }) => {
    const editorPane = page.locator('.pane--editor')
    const previewPane = page.locator('.pane--preview')
    const toggleIcon = page.locator('.pane-divider-toggle-icon')

    await expect(editorPane).toHaveClass(/pane--editor-collapsed/)
    await expect(previewPane).not.toHaveClass(/pane--preview-collapsed/)

    const previewHeight = await previewPane.evaluate(
      (el) => el.getBoundingClientRect().height,
    )
    expect(previewHeight).toBeGreaterThan(300)

    // Preview is below the collapsed editor, so the chevron points down.
    await expect(toggleIcon).toHaveCSS('transform', 'matrix(0, -1, 1, 0, 0, 0)')
  },
)

Then('the mobile header fits all controls on one row', async ({ page }) => {
  const header = page.getByRole('banner')
  await expect(
    page.locator('.preview-score-controls').getByRole('button'),
  ).toHaveCount(3)
  const buttons = header.getByRole('button')
  await expect(buttons).toHaveCount(5)
  await expect(buttons.nth(2)).toHaveAccessibleName('Share')
  await expect(buttons.nth(3)).toHaveAccessibleName('Export')
  for (const button of await buttons.all()) {
    await expect(button).toBeInViewport({ ratio: 1 })
  }
  const tops = await buttons.evaluateAll((elements) =>
    elements.map((element) => element.getBoundingClientRect().top),
  )
  expect(Math.max(...tops) - Math.min(...tops)).toBeLessThan(2)
  expect(await header.evaluate((el) => el.scrollWidth)).toBe(375)
})

When('I open the Sections drawer and select Verse', async ({ page }) => {
  await page.getByRole('button', { name: 'Sections', exact: true }).click()
  const sheet = page.getByRole('dialog', { name: 'Sections' })
  const verse = sheet.getByRole('menuitem', { name: 'Verse' })
  await expect(verse).toBeInViewport({ ratio: 1 })
  const sheetBox = await sheet.boundingBox()
  expect(sheetBox?.height).toBeLessThan(350)
  expect(
    await verse.evaluate((el) => el.getBoundingClientRect().height),
  ).toBeGreaterThanOrEqual(48)
  await verse.click()
})

Then('the section trigger shows Verse', async ({ page }) => {
  await expect(
    page.getByRole('button', { name: 'Sections: Verse' }),
  ).toBeVisible()
})

When('I click the pane-divider toggle', async ({ page }) => {
  await page.locator('.pane-divider-toggle').click()
})

When('I click the pane-divider toggle again', async ({ page }) => {
  await page.locator('.pane-divider-toggle').click()
})

Then(
  'the editor pane is shown and the preview pane is collapsed',
  async ({ page }) => {
    const editorPane = page.locator('.pane--editor')
    const previewPane = page.locator('.pane--preview')
    const toggleIcon = page.locator('.pane-divider-toggle-icon')

    await expect(editorPane).not.toHaveClass(/pane--editor-collapsed/)
    await expect(previewPane).toHaveClass(/pane--preview-collapsed/)
    await expect(page.locator('.monaco-editor')).toBeVisible()

    // Editor is now the visible pane, above the collapsed preview, so the
    // chevron points up.
    await expect(toggleIcon).toHaveCSS('transform', 'matrix(0, 1, -1, 0, 0, 0)')

    await expect
      .poll(
        async () =>
          previewPane.evaluate((el) => el.getBoundingClientRect().height),
        { timeout: 3_000 },
      )
      .toBeLessThan(2)
  },
)

Then(
  'the editor pane is collapsed and the preview pane is shown again',
  async ({ page }) => {
    const editorPane = page.locator('.pane--editor')
    const previewPane = page.locator('.pane--preview')

    await expect(editorPane).toHaveClass(/pane--editor-collapsed/)
    await expect(previewPane).not.toHaveClass(/pane--preview-collapsed/)
  },
)

Given(
  "the mobile browser's 100vh is taller than its visible area",
  async ({ page }) => {
    // On real phones `100vh` is the *large* viewport (as if the URL bar were
    // hidden), so anything sized to it overflows the visible area by the URL
    // bar's height. Desktop Chromium's mobile emulation has no URL bar, so
    // `100vh` always equals the visible height there — simulate the gap by
    // making `.app` taller than the viewport the way a phone would.
    await waitForAssetLoadingBannerGone(page)
    await page.addStyleTag({
      content: '.app { height: calc(100vh + 120px) !important; }',
    })
  },
)

When(
  'I scroll the page with the pointer over the toolbars',
  async ({ page }) => {
    const box = await page.locator('.app-header').boundingBox()
    if (box == null) throw new Error('app header is not rendered')
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
    await page.mouse.wheel(0, 300)
    // Give the scroll a frame to land before asserting it didn't happen.
    await page.evaluate(
      () => new Promise((resolve) => requestAnimationFrame(resolve)),
    )
  },
)

Then('the page itself does not scroll', async ({ page }) => {
  expect(await page.evaluate(() => window.scrollY)).toBe(0)
})

Then(
  'the toolbars stay pinned at the top of the viewport',
  async ({ page }) => {
    const header = page.getByRole('banner')
    await expect(header).toBeInViewport({ ratio: 1 })
    expect(await header.evaluate((el) => el.getBoundingClientRect().top)).toBe(
      0,
    )
    await expect(page.getByRole('toolbar', { name: 'Preview' })).toBeInViewport(
      { ratio: 1 },
    )
  },
)

When('I open the Export dropdown menu', async ({ page }) => {
  const menuButton = page.getByRole('button', { name: 'Export', exact: true })
  await expect(menuButton).toBeEnabled({ timeout: 30_000 })
  await menuButton.click()
})

Given('a short mobile viewport', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 250 })
})

Then('every export menu item can be scrolled into view', async ({ page }) => {
  const menu = page.getByRole('dialog')
  await expect(menu).toBeVisible()
  const sheetHeight = await menu.evaluate(
    (el) => el.getBoundingClientRect().height,
  )
  expect(sheetHeight).toBeLessThanOrEqual(212.5)
  await expect(menu.getByRole('heading', { name: 'Export' })).toBeInViewport()

  const items = await menu.getByRole('menuitem').all()
  expect(items.length).toBeGreaterThan(0)
  await expect(menu.getByRole('menuitem').last()).not.toBeInViewport()
  for (const item of items) {
    await item.scrollIntoViewIfNeeded()
    await expect(item).toBeInViewport({ ratio: 1 })
  }
  await expect(menu.getByRole('heading', { name: 'Export' })).toBeInViewport()
})

Then(
  'the Parts drawer shows changes to visibility and solo',
  async ({ page }) => {
    await partsTrigger(page).click()
    await expect(page.getByRole('dialog', { name: 'Parts' })).toBeVisible()
    const show = partSetting(page, 'Show', 'M')
    const solo = partSetting(page, 'Solo', 'M')
    await expect(show).toBeChecked()
    await expect(solo).not.toBeChecked()
    await show.click()
    await expect(show).not.toBeChecked()
    await solo.click()
    await expect(solo).toBeChecked()
  },
)

Then(
  'compact header controls show tooltips on hover and keyboard focus',
  async ({ page }) => {
    await waitForAssetLoadingBannerGone(page)
    const header = page.getByRole('banner')
    const tooltip = page.locator('.editor-toolbar-tooltip-content')
    await page.getByRole('button', { name: 'Parts', exact: true }).hover()
    await expect(tooltip.filter({ hasText: 'Parts' })).toBeVisible()
    await header.getByRole('button', { name: 'Sign in', exact: true }).focus()
    await expect(tooltip.filter({ hasText: 'Sign in' })).toBeVisible()
  },
)
