import { expect } from '@playwright/test'
import {
  PLAYBACK_CURSOR_FILL,
  PLAYBACK_LYRIC_FILL,
} from '../../../src/components/usePlaybackCursor'
import { rectVariantSelector, tagSelector } from '../../../src/dataAttributes'
import { Given, Then, When } from './fixtures'

const source = [
  'metadata { title "playback cursor export test" },',
  '',
  'parts ["Melody" [M]: notes, "Verse" [V]: lyrics [M]],',
  '',
  'score """',
  '    (bpm=30 key=C4 time=4/4)',
  '    [M] 1 2',
  '    [V] 濁 浪',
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

Then('the first note shows the playback cursor highlight', async ({ page }) => {
  await expect(
    page.locator(
      `${tagSelector('note', { sourcePartIndex: 0, noteId: 0 })} ${rectVariantSelector('playback-cursor-rect')}`,
    ),
  ).toHaveAttribute('fill', PLAYBACK_CURSOR_FILL, { timeout: 20_000 })
})

const firstLyricGroup = tagSelector('playback-lyric', {
  sourcePartIndex: 0,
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
  const nextLyric = page.locator(
    `${tagSelector('playback-lyric', {
      sourcePartIndex: 0,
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
