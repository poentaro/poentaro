import { expect } from '@playwright/test'
import {
  PLAYBACK_CURSOR_FILL,
  PLAYBACK_LYRIC_FILL,
} from '../../../src/components/usePlaybackCursor'
import { rectVariantSelector, tagSelector } from '../../../src/dataAttributes'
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
  await page.waitForSelector(tagSelector('measure', { index: 0 }), {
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
  await expect(cursor).toHaveCount(1)
  await expect(cursor).toHaveAttribute('fill', PLAYBACK_CURSOR_FILL, {
    timeout: 20_000,
  })
})

const firstLyricGroup = tagSelector('playback-lyric', {
  sourcePartIndex: 1,
  noteId: 0,
})
const firstLyricGlyph = `${firstLyricGroup} text`

Then('its lyric glyph is highlighted', async ({ page }) => {
  const lyric = page.locator(firstLyricGlyph)
  await expect(lyric).toHaveText('濁')
  await expect(page.locator(firstLyricGroup)).toHaveAttribute(
    'fill',
    PLAYBACK_LYRIC_FILL,
  )
  await expect(lyric).not.toHaveCSS('fill', 'rgb(0, 0, 0)')
  const cursorBounds = await page.locator(sharedCursor).boundingBox()
  const lyricBounds = await lyric.boundingBox()
  if (!cursorBounds || !lyricBounds) throw new Error('Missing note or lyric')
  expect(cursorBounds.y + cursorBounds.height).toBeLessThanOrEqual(
    lyricBounds.y,
  )
  const nextLyric = page.locator(
    `${tagSelector('playback-lyric', {
      sourcePartIndex: 1,
      noteId: 1,
    })} text`,
  )
  await expect(nextLyric).toHaveText('浪')
  await expect(nextLyric).toHaveCSS('fill', 'rgb(0, 0, 0)')
})

When('I pause the inline audio player', async ({ page }) => {
  await page
    .locator('.preview-audio-player')
    .evaluate((el: HTMLAudioElement) => el.pause())
})

Then('the lyric glyph returns to its original color', async ({ page }) => {
  await expect(page.locator(firstLyricGlyph)).toHaveCSS('fill', 'rgb(0, 0, 0)')
})
