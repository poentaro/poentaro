import { expect } from '@playwright/test'
import { PLAYBACK_CURSOR_FILL } from '../../../src/components/usePlaybackCursor'
import {
  rectVariantSelector,
  tagSelector,
  variantSelector,
} from '../../../src/dataAttributes'
import { previewTarget } from '../../previewTargets'
import { Given, Then, When } from './fixtures'

// D's notes share A's row. The lyric belongs to D even though the
// only visible note cursor is keyed to A and stops above the lyric row.
const source = [
  'metadata { title "Shared note row", merge duplicate measures across parts: yes },',
  'parts ["Upper voice" [A]: notes, "Lower voice" [D]: notes, "Lower lyrics" [Dv]: lyrics [D]],',
  'score """',
  '    bpm=45 key=C4 time=4/4',
  '    [A] 6 5 4 3',
  '    [D] 6 5 4 3',
  '    [Dv] 濁 浪 退 去',
  '    """,',
].join('\n')

Given('the playback-cursor export test fixture is loaded', async ({ page }) => {
  await page.addInitScript((src) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'playback-cursor-export-test.poentaro',
        userFiles: { 'playback-cursor-export-test.poentaro': src },
        bin: {},
        fileIds: {
          'playback-cursor-export-test.poentaro':
            'playback-cursor-export-test-id-001',
        },
      }),
    )
  }, source)
  await page.goto('/')
  await page.waitForSelector('.monaco-editor .view-lines', { timeout: 15_000 })
  await previewTarget(page, 'measure-click-target', { index: 0 }).waitFor({
    timeout: 10_000,
  })
})

Then(
  'the inline audio player is visible with a blob src, as seen in playback cursor export',
  async ({ page }) => {
    const audioPlayer = page.locator('.preview-audio-player')
    await expect(audioPlayer).toBeVisible({ timeout: 15_000 })
    await expect(audioPlayer).toHaveAttribute('src', /^blob:/)
  },
)

When('I play the inline audio player', async ({ page }) => {
  const audioPlayer = page.locator('.preview-audio-player')
  await audioPlayer.evaluate((el: HTMLAudioElement) => el.play())
})

const sharedCursor = `${tagSelector('note', { noteId: 0 })} ${rectVariantSelector('playback-cursor-rect')}`

Then('the first note shows the playback cursor highlight', async ({ page }) => {
  const cursor = page.locator(sharedCursor)
  await expect(cursor).toHaveAttribute('fill', PLAYBACK_CURSOR_FILL, {
    timeout: 20_000,
  })
  await expect(cursor).toHaveCount(1)
})

const firstLyricGroup = tagSelector('playback-lyric', {
  sourcePartIndex: 1,
  noteId: 0,
})
const lyricGlyphs = `text${variantSelector('lyric')}`
const firstLyricBackground = `${firstLyricGroup} ${rectVariantSelector('playback-lyric-rect')}`

Then('its lyric shows a red background behind black text', async ({ page }) => {
  const lyric = page.locator(lyricGlyphs).filter({ hasText: '濁' })
  await expect(lyric).toHaveText('濁')
  await expect(page.locator(firstLyricBackground)).toHaveAttribute(
    'fill',
    PLAYBACK_CURSOR_FILL,
  )
  await expect(lyric).toHaveCSS('fill', 'rgb(0, 0, 0)')
  const cursorBounds = await page.locator(sharedCursor).boundingBox()
  const lyricBounds = await lyric.boundingBox()
  const backgroundBounds = await page
    .locator(firstLyricBackground)
    .boundingBox()
  if (!cursorBounds || !lyricBounds || !backgroundBounds)
    throw new Error('Missing note, lyric, or background')
  expect(backgroundBounds.x).toBeCloseTo(cursorBounds.x)
  expect(backgroundBounds.width).toBeCloseTo(cursorBounds.width)
  expect(cursorBounds.y + cursorBounds.height).toBeLessThanOrEqual(
    lyricBounds.y,
  )
  const nextLyric = tagSelector('playback-lyric', {
    sourcePartIndex: 1,
    noteId: 1,
  })
  await expect(
    page.locator(lyricGlyphs).filter({ hasText: '浪' }),
  ).toBeVisible()
  // Only a sounding syllable's background is drawn.
  await expect(
    page.locator(`${nextLyric} ${rectVariantSelector('playback-lyric-rect')}`),
  ).toHaveCount(0)
})

When('I pause the inline audio player', async ({ page }) => {
  await page
    .locator('.preview-audio-player')
    .evaluate((el: HTMLAudioElement) => el.pause())
})

Then('the lyric background clears', async ({ page }) => {
  // Only a sounding syllable's background is drawn.
  await expect(page.locator(firstLyricBackground)).toHaveCount(0)
  await expect(page.locator(lyricGlyphs).filter({ hasText: '濁' })).toHaveCSS(
    'fill',
    'rgb(0, 0, 0)',
  )
})
