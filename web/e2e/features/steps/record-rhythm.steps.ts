import type { Page } from '@playwright/test'
import { expect } from '@playwright/test'
import { PLAYBACK_CURSOR_FILL } from '../../../src/components/usePlaybackCursor'
import { rectVariantSelector, tagSelector } from '../../../src/dataAttributes'
import { clickThenStableClick } from '../../rangeSelectHelpers'
import { Given, Then, When } from './fixtures'

/** The user's "Rhythm practice" score, one measure per system so each
 * measure draws its own bar number, and line 6 inside measure 1 (where the
 * bar-number step parks the cursor). */
const RHYTHM_PRACTICE = [
  'metadata { title "Rhythm and pitch", max measures per system 1 },',
  'parts ["Melody" [M]: notes, "Bass" [B]: notes],',
  '',
  'score """',
  'time=4/4 key=C4 bpm=100',
  '[M] 1 2 3 4',
  '[B] 1 - 5 -',
  '',
  "[M] 5 6 7 1'",
  '[B] 5 - 1 -',
  '""",',
].join('\n')

/** A sung part with nothing written in measure 1, in a score whose lyrics
 * have an alternative line (a second `[l]` line in measure 2). */
const ALTERNATIVE_LYRIC_LINE = [
  'metadata { title "Alternative lyric line", max measures per system 1 },',
  'parts ["Chords" [c]: chords, "Lyrics" [l]: lyrics [c], "Sing" [s]: notes],',
  '',
  'score """',
  'time=4/4 key=C4 bpm=100',
  '[c] 1 - - -',
  '[l] la la',
  '',
  '[s] 5 6 7 1',
  '[c] 4 - - -',
  '[l] la la',
  '[l] lo lo',
  '""",',
].join('\n')

const SCORES: Record<string, string> = {
  'the two-part rhythm practice score': RHYTHM_PRACTICE,
  'a score with a slur across two measures': RHYTHM_PRACTICE.replace(
    '[M] 1 2 3 4',
    '[M] 1 2 3 (4',
  ).replace('[M] 5 6 7', '[M] 5) 6 7'),
  'a score with a slurred melody': RHYTHM_PRACTICE.replace(
    '1 2 3 4',
    '(1 2) 3 4',
  ),
  'a score with an alternative lyric line': ALTERNATIVE_LYRIC_LINE,
}

Given('{string} is loaded', async ({ page }, name: string) => {
  const source = SCORES[name]
  if (!source) throw new Error(`No score named ${name}`)
  await page.addInitScript((source) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'rhythm-practice.poentaro',
        userFiles: { 'rhythm-practice.poentaro': source },
        bin: {},
        fileIds: { 'rhythm-practice.poentaro': 'rhythm-practice-id-001' },
      }),
    )
  }, source)
  await page.goto('/')
  await page.waitForSelector('[data-testid="play-measure-button"]', {
    timeout: 15_000,
  })
})

const writtenText = new WeakMap<Page, string>()

function dialogPreview(page: Page) {
  return page.getByRole('dialog').locator('figure.score-input-preview')
}

When('I open the {string} dialog', async ({ page }, label: string) => {
  const button = page.getByRole('button', { name: label, exact: true })
  await expect(button).toBeEnabled({ timeout: 10_000 })
  await button.click()
  await expect(page.getByRole('dialog')).toBeVisible()
})

When('I start recording', async ({ page }) => {
  await page.getByRole('dialog').getByRole('button', { name: 'Record' }).click()
})

async function recordTaps(page: Page, taps: number, tap: () => Promise<void>) {
  const status = page.getByRole('dialog').getByRole('status')
  // Keep tapping until playback passes the count-in and the dialog counts the take.
  await expect(async () => {
    await tap()
    await expect(status).toContainText(`· ${taps} taps`, { timeout: 300 })
  }).toPass({ timeout: 20_000, intervals: [250] })
}

When(
  'I tap Space {int} times after the count-in',
  async ({ page }, taps: number) => {
    await expect(
      page.getByRole('dialog', { name: 'Record Rhythm' }),
    ).toBeFocused()
    await recordTaps(page, taps, () => page.keyboard.press('Space'))
  },
)

When(
  'I click the score preview {int} times after the count-in',
  async ({ page }, taps: number) => {
    await recordTaps(page, taps, () => dialogPreview(page).click())
  },
)

Then('the {word} rhythm preview is shown', async ({ page }, kind: string) => {
  const name = kind === 'written' ? 'Written rhythm' : 'Captured rhythm'
  const figure = page.getByRole('figure', { name })
  await expect(figure.locator('svg')).not.toHaveCount(0, { timeout: 10_000 })
  if (kind === 'written')
    writtenText.set(page, (await figure.textContent()) ?? '')
})

Then(
  "the dialog's preview no longer reads as the written rhythm",
  async ({ page }) => {
    const written = writtenText.get(page)
    await expect(dialogPreview(page)).not.toHaveText(written ?? '', {
      timeout: 10_000,
    })
  },
)

When('I stop recording', async ({ page }) => {
  await page.getByRole('dialog').getByRole('button', { name: 'Stop' }).click()
})

When('I select both measures for rhythm recording', async ({ page }) => {
  const barNumber = (index: number) =>
    page.locator(
      `${tagSelector('bar-number', { index })} > ${rectVariantSelector('bar-number-click-target')}`,
    )
  await clickThenStableClick(page, barNumber(0), barNumber(1))
})

Then('playing the rhythm scrolls to the active cursor', async ({ page }) => {
  const dialog = page.getByRole('dialog', { name: 'Record Rhythm' })
  const preview = dialog.getByRole('figure', { name: 'Captured rhythm' })
  const rects = preview.locator(rectVariantSelector('playback-cursor-rect'))
  await expect(rects.first()).toBeAttached()
  const continuationIndex = await rects.evaluateAll(
    (elements) =>
      elements
        .map((element, index) => ({
          index,
          y: element.getBoundingClientRect().top,
        }))
        .sort((a, b) => b.y - a.y)[0]?.index,
  )
  if (continuationIndex === undefined)
    throw new Error('No rhythm cursor targets')
  const continuation = rects.nth(continuationIndex)
  const cursor = rects.and(preview.locator(`[fill="${PLAYBACK_CURSOR_FILL}"]`))
  const rectHeight = await continuation.evaluate(
    (element) => element.getBoundingClientRect().height,
  )
  await preview.evaluate((element, height) => {
    element.style.maxHeight = `${height + 16}px`
    element.scrollTop = 0
  }, rectHeight)
  await expect(continuation).not.toBeInViewport({ ratio: 0.95 })

  await dialog.getByRole('button', { name: 'Play rhythm' }).click()
  await expect(continuation).toHaveAttribute('fill', PLAYBACK_CURSOR_FILL)
  await expect(continuation).toBeInViewport({ ratio: 0.95 })
  expect(
    await preview.evaluate((element) => element.scrollTop),
  ).toBeGreaterThan(0)

  await dialog.getByRole('button', { name: 'Stop rhythm' }).click()
  await expect(cursor).toHaveCount(0)
})

Then('I can apply the take across the slur', async ({ page }) => {
  const dialog = page.getByRole('dialog', { name: 'Record Rhythm' })
  await dialog
    .getByRole('button', { name: 'Apply Rhythm', exact: true })
    .click()
  await expect(dialog).toBeHidden()
})

When(
  'I tap Space {int} milliseconds before the first beat',
  async ({ page }, milliseconds: number) => {
    const dialog = page.getByRole('dialog', { name: 'Record Rhythm' })
    await expect(dialog).toBeFocused()
    await expect(dialog.getByRole('status')).toContainText('· 0 taps')
    // The fixture has a four-beat count-in at 120 BPM. Pin the media clock
    // just for the keydown so browser scheduling cannot move it past beat one.
    await page.evaluate(
      (onset) => {
        const media = HTMLMediaElement.prototype
        const clock = Object.getOwnPropertyDescriptor(media, 'currentTime')
        if (!clock?.get) throw new Error('Media clock is unavailable')
        Object.defineProperty(media, 'currentTime', {
          ...clock,
          get: () => onset,
        })
        window.addEventListener(
          'keydown',
          () =>
            queueMicrotask(() =>
              Object.defineProperty(media, 'currentTime', clock),
            ),
          { once: true },
        )
      },
      4 * (60 / 120) - milliseconds / 1_000,
    )
    await page.keyboard.press('Space')
  },
)
