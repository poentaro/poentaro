import { expect, type Page, test } from '@playwright/test'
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
  const buttons = page
    .getByRole('toolbar', { name: 'Sequence' })
    .locator('button.section-jump-btn')
  await expect(buttons).toHaveCount(3, { timeout: 15_000 })
  await buttons.nth(0).click()
})

When('I select the first entry in the Sequence drawer', async ({ page }) => {
  await page.getByRole('button', { name: 'Sequence', exact: true }).click()
  await page
    .getByRole('dialog', { name: 'Sequence' })
    .getByRole('menuitem', { name: 'A', exact: true })
    .click()
})

Then(
  'the sequence playback button aria-label says {string}',
  async ({ page }, label: string) => {
    const playBtn = page.getByTestId('play-from-current-measure-button')
    await expect(playBtn).toHaveAttribute('aria-label', label)
  },
)

Then(
  'the play-from-current-measure button becomes enabled once the soundfont loads',
  async ({ page }) => {
    const playBtn = page.getByTestId('play-from-current-measure-button')
    // The button stays disabled until the soundfont (a real ~30 MB asset)
    // finishes loading; wait for that instead of asserting a fixed delay.
    await expect(playBtn).toBeEnabled({ timeout: 30_000 })
  },
)

When('I click the play-from-current-measure button', async ({ page }) => {
  const playBtn = page.getByTestId('play-from-current-measure-button')
  await playBtn.click()
})

Then(
  'the play-from-current-measure button shows the playing state',
  async ({ page }) => {
    const playBtn = page.getByTestId('play-from-current-measure-button')
    await expect(playBtn).toHaveClass(/play-from-measure-btn--playing/, {
      timeout: 5_000,
    })
  },
)

Then(
  'the play-from-current-measure button eventually stops showing the playing state',
  async ({ page }) => {
    const playBtn = page.getByTestId('play-from-current-measure-button')
    // Measure 0 ("1 2 3 4") is short — playback should finish and the button
    // should revert to its normal (non-playing) state on its own. Generous
    // timeout: real-time `<audio>` playback duration is sensitive to CPU
    // throttling/contention in sandboxed/CI runners, so wall-clock completion
    // can lag well past the audio's nominal duration (see FLAKY_TESTS.md).
    await expect(playBtn).not.toHaveClass(/play-from-measure-btn--playing/, {
      timeout: 30_000,
    })
  },
)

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
  for (const id of [
    'metronome-toggle',
    'play-measure-button',
    'play-from-current-measure-button',
    'play-all-button',
  ]) {
    const button = toolbar.getByTestId(id)
    await expect(button).toBeInViewport({ ratio: 1 })
    await expect(page.locator('.app-header').getByTestId(id)).toHaveCount(0)
  }
  const buttons = toolbar.getByRole('button')
  await expect(buttons).toHaveCount(8)
  for (const button of await buttons.all()) {
    await expect(button).toBeInViewport({ ratio: 1 })
  }
  const rows = await buttons.evaluateAll((elements) =>
    Array.from(
      new Set(elements.map((element) => element.getBoundingClientRect().top)),
    ),
  )
  expect(rows).toHaveLength(1)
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

Then(
  'Selection and Sequence have visible playback labels',
  async ({ page }) => {
    const toolbar = page.getByRole('toolbar', { name: 'Preview' })
    await expect(
      toolbar
        .getByTestId('play-measure-button')
        .getByText('Selection', { exact: true }),
    ).toBeVisible()
    await expect(
      toolbar
        .getByTestId('play-from-current-measure-button')
        .getByText('Sequence', { exact: true }),
    ).toBeVisible()
  },
)

async function setWideDesktopViewport({ page }: { page: Page }) {
  await page.setViewportSize({ width: 1800, height: 900 })
}

Given('a wide desktop viewport for preview playback', setWideDesktopViewport)
When('I restore the wide desktop viewport', setWideDesktopViewport)

When(
  'I resize the desktop window to narrow the preview pane',
  async ({ page }) => {
    await page.setViewportSize({ width: 1355, height: 900 })
  },
)
