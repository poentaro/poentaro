import { expect } from '@playwright/test'
import { Given, Then } from './fixtures'

// The first measure is the four open strings, lowest first. The last note,
// an octave below the open E string, is off the neck.
const SOURCE = [
  'metadata { title "Bass Tab View Test" },',
  '',
  'parts ["Bass" [B]: notes],',
  '',
  'score """',
  '    (bpm=120 key=E1 time=4/4)',
  "    [B] 1 4 7b 3b'",
  '',
  '    [B] 5 4# 1 1,',
  '    """,',
].join('\n')

Given(
  'a bass line is loaded for the bass tab notation view',
  async ({ page }) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'bass.poentaro',
          userFiles: { 'bass.poentaro': src },
          bin: {},
          fileIds: { 'bass.poentaro': crypto.randomUUID() },
        }),
      )
    }, SOURCE)
    await page.goto('/')
    await page.waitForSelector('.preview-page', { timeout: 15_000 })
  },
)

Then(
  'the first {int} note heads climb one string at a time',
  async ({ page }, count: number) => {
    const heads = page.locator('.preview-page text[data-variant="note-head"]')
    const heights = await heads.evaluateAll((elements) =>
      elements.map((element) => element.getBoundingClientRect().y),
    )
    const climbs = heights
      .slice(1, count)
      .map((height, index) => (heights[index] ?? 0) - height)
    expect(climbs).toHaveLength(count - 1)
    for (const climb of climbs) {
      expect(climb).toBeGreaterThan(0)
      expect(climb).toBeCloseTo(climbs[0] ?? 0, 1)
    }
  },
)
