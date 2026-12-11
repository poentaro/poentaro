import { expect, type Page, test } from '@playwright/test'
import { pickScoreNavigationEntry } from '../../scoreNavigationHelpers'
import { Given, Then, When } from './fixtures'

/**
 * Same `sequence [...]` source as sequence-jump-toolbar.spec.ts — see that file
 * for the annotated line breakdown.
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
  'a sequence-test source {string} is loaded with the disk cache workaround',
  async ({ page }, _sequence: string) => {
    test.setTimeout(75_000)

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
  },
)

When('I select the first sequence toolbar entry', async ({ page }) => {
  await pickScoreNavigationEntry(page, 0)
})

When('I select the first entry in the Sequence drawer', async ({ page }) => {
  await page.getByRole('button', { name: 'Sequence', exact: true }).click()
  await page
    .getByRole('dialog', { name: 'Sequence' })
    .getByRole('menuitem', { name: 'A', exact: true })
    .click()
})

When('I choose Play from current measure', async ({ page }) => {
  await page
    .getByRole('button', { name: 'Play', exact: true })
    .click({ timeout: 30_000 })
  await page
    .getByRole('menuitem', { name: /^Play from current measure/ })
    .click()
})

Then('sequence playback starts', async ({ page }) => {
  await expect(
    page.getByRole('button', { name: 'Pause playback', exact: true }),
  ).toBeVisible({ timeout: 15_000 })
})

When('I pause score playback from the toolbar', async ({ page }) => {
  await page
    .getByRole('button', { name: 'Pause playback', exact: true })
    .click()
})

Then('sequence playback finishes', async ({ page }) => {
  await expect(
    page.getByRole('button', { name: 'Play', exact: true }),
  ).toBeVisible({ timeout: 30_000 })
})

Given('a 320px viewport for preview playback', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 700 })
})

When('I enter fullscreen preview', async ({ page }) => {
  const toolbar = page.getByRole('toolbar', { name: 'Preview' })
  await toolbar.getByRole('button', { name: 'Fullscreen preview' }).click()
  await expect(page.locator('.app-header')).toBeHidden()
})

Then('all playback controls fit in the preview toolbar', async ({ page }) => {
  const toolbar = page.getByRole('toolbar', { name: 'Preview' })
  for (const id of ['metronome-toggle', 'play-measure-button']) {
    const button = toolbar.getByTestId(id)
    await expect(button).toBeInViewport({ ratio: 1 })
    await expect(page.locator('.app-header').getByTestId(id)).toHaveCount(0)
  }
  const buttons = toolbar.getByRole('button')
  await expect(
    toolbar.getByRole('button', { name: 'Play', exact: true }),
  ).toBeInViewport({ ratio: 1 })
  for (const button of await buttons.all()) {
    await expect(button).toBeInViewport({ ratio: 1 })
  }
  const rows = await buttons.evaluateAll((elements) =>
    Array.from(
      new Set(
        elements.map((element) =>
          Math.round(element.getBoundingClientRect().top),
        ),
      ),
    ),
  )
  expect(rows).toHaveLength(1)
  // Buttons shrink to fit instead of folding into a menu, but never below a
  // 24px tap target.
  for (const box of await buttons.evaluateAll((elements) =>
    elements.map((element) => element.getBoundingClientRect().width),
  )) {
    expect(box).toBeGreaterThanOrEqual(24)
  }
  await expect(
    toolbar.getByRole('button', { name: 'Fullscreen preview' }),
  ).toBeInViewport({ ratio: 1 })
  for (const label of await toolbar.locator('.preview-toolbar-label').all()) {
    await expect(label).toBeHidden()
  }
  expect(
    await toolbar.evaluate((element) => element.scrollWidth),
  ).toBeLessThanOrEqual(
    await toolbar.evaluate((element) => element.clientWidth),
  )
})

When('I toggle the metronome in the preview toolbar', async ({ page }) => {
  await page
    .getByRole('toolbar', { name: 'Preview' })
    .getByTestId('metronome-toggle')
    .click({ timeout: 30_000 })
})

Then('the metronome is enabled in the preview toolbar', async ({ page }) => {
  await expect(
    page
      .getByRole('toolbar', { name: 'Preview' })
      .getByTestId('metronome-toggle'),
  ).toHaveAttribute('aria-pressed', 'true')
})

Then('Selection and Play have visible playback labels', async ({ page }) => {
  const toolbar = page.getByRole('toolbar', { name: 'Preview' })
  await expect(
    toolbar
      .getByTestId('play-measure-button')
      .getByText('Selection', { exact: true }),
  ).toBeVisible()
  await expect(
    toolbar
      .getByRole('button', { name: 'Play', exact: true })
      .getByText('Play', { exact: true }),
  ).toBeVisible()
})

async function setWideDesktopViewport({ page }: { page: Page }) {
  await page.setViewportSize({ width: 1800, height: 900 })
}

Given('a wide desktop viewport for preview playback', setWideDesktopViewport)
When('I restore the wide desktop viewport', setWideDesktopViewport)

When('I resize the desktop window to 600px', async ({ page }) => {
  await page.setViewportSize({ width: 600, height: 900 })
})

Then(
  'the preview toolbar spans the workspace above both panes',
  async ({ page }) => {
    const toolbar = page.getByRole('toolbar', { name: 'Preview', exact: true })
    // The asset loading banner can disappear between independent layout reads.
    await expect
      .poll(() =>
        toolbar.evaluate((element) => {
          const bounds = element.getBoundingClientRect()
          const panes = document.querySelector('.workspace-panes')
          return {
            fullWidth: bounds.width === window.innerWidth,
            abovePanes: bounds.bottom === panes?.getBoundingClientRect().top,
          }
        }),
      )
      .toEqual({ fullWidth: true, abovePanes: true })
  },
)
