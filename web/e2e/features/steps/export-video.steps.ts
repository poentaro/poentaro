import { readFile } from 'node:fs/promises'
import { type Download, expect, type Page } from '@playwright/test'
import { togglePart } from '../../partMenuHelpers'
import { Given, Then, When } from './fixtures'

/** At 120 bpm a measure lasts 2 s. The harmony rests for the first two of
 * the four, so on its own it plays for 4 s. The count-in adds 2 s and the
 * ending 1 s. */
const SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody" [M]: notes, "Harmony" [H]: notes],',
  '',
  'score """',
  '    (bpm=120 key=C4 time=4/4)',
  '    [M] 1 2 3 4',
  '',
  '    [M] 5 6 7 1',
  '',
  '    [M] 1 2 3 4',
  '    [H] 3 4 5 6',
  '',
  '    [M] 5 6 7 1',
  '    [H] 3 4 5 6',
  '    """,',
].join('\n')

const downloads = new WeakMap<Page, Download>()

function videoDialog(page: Page) {
  return page.getByRole('dialog', { name: 'Video' })
}

Given('the two-part video export source is loaded', async ({ page }) => {
  await page.addInitScript((source) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'test.poentaro',
        userFiles: { 'test.poentaro': source },
        bin: {},
        fileIds: { 'test.poentaro': crypto.randomUUID() },
      }),
    )
  }, SOURCE)
  await page.goto('/')
  await page.waitForSelector('.preview-page', { timeout: 15_000 })
})

Given(
  'I hide part {string} before exporting the video',
  async ({ page }, part: string) => {
    await togglePart(page, 'Show', part)
  },
)

When(
  'I choose {string} from the export menu',
  async ({ page }, name: string) => {
    const button = page.getByRole('button', { name: 'Export', exact: true })
    await expect(button).toBeEnabled({ timeout: 30_000 })
    await button.click()
    const item = page.getByRole('menuitem', { name, exact: true })
    await expect(item).toBeEnabled({ timeout: 30_000 })
    await item.click()
  },
)

When('I choose the {string} video shape', async ({ page }, name: string) => {
  await videoDialog(page).getByRole('button', { name }).click()
})

When('I cancel the video export', async ({ page }) => {
  await videoDialog(page).getByRole('button', { name: 'Cancel' }).click()
})

Given('the video export status is recorded', async ({ page }) => {
  // A short score's stages pass too fast to catch by looking.
  await page.evaluate(() => {
    const seen = new Set<string>()
    new MutationObserver(() => {
      const text = document.querySelector('.video-export-status')?.textContent
      if (text) seen.add(text)
      document.body.dataset.videoExportStatuses = [...seen].join('\n')
    }).observe(document.body, {
      childList: true,
      characterData: true,
      subtree: true,
    })
  })
})

Then(
  'the video export status said {string} with the time made and a percentage',
  async ({ page }, stage: string) => {
    const statuses = await page.evaluate(
      () => document.body.dataset.videoExportStatuses,
    )
    expect(statuses).toMatch(
      new RegExp(`^${stage}\\d+:\\d\\d / 0:11 · \\d+%$`, 'm'),
    )
  },
)

Then('the video dialog is closed', async ({ page }) => {
  await expect(videoDialog(page)).toBeHidden()
})

Then(
  'the video dialog plays a {int} by {int} video lasting about {int} seconds',
  async ({ page }, width: number, height: number, seconds: number) => {
    const video = videoDialog(page).locator('video')
    await expect(video).toBeVisible({ timeout: 60_000 })
    await expect
      .poll(() =>
        video.evaluate((element: HTMLVideoElement) => ({
          width: element.videoWidth,
          height: element.videoHeight,
          seconds: Math.round(element.duration),
        })),
      )
      .toEqual({ width, height, seconds })
  },
)

When('I download the video', async ({ page }) => {
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    videoDialog(page).getByRole('link', { name: 'Download' }).click(),
  ])
  downloads.set(page, download)
})

Then(
  'the downloaded video is an MP4 named {string}',
  async ({ page }, filename: string) => {
    const download = downloads.get(page)
    expect(download?.suggestedFilename()).toBe(filename)
    const bytes = await readFile((await download?.path()) ?? '')
    expect(bytes.subarray(4, 8).toString('latin1')).toBe('ftyp')
    // Both tracks: H.264 pictures and AAC sound.
    expect(bytes.includes('avc1')).toBe(true)
    expect(bytes.includes('mp4a')).toBe(true)
  },
)
