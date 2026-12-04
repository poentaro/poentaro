import { expect } from '@playwright/test'
import { rectVariantSelector, tagSelector } from '../../../src/dataAttributes'
import { stableBoundingBox } from '../../rangeSelectHelpers'
import { Given, Then } from './fixtures'

/** A note selection ends at the note row so the lyric remains independently selectable. */
const source = [
  'metadata { title "note click target lyric row test", max measures per system 48 },',
  '',
  'parts ["Melody" [M]: notes, "Melody lyrics" [Mv1]: lyrics [M]],',
  '',
  'score """',
  '[M] 1 2 3 4',
  '[Mv1] do re mi fa',
  '""",',
].join('\n')

Given(
  'the note click target lyric row test fixture is loaded and lyrics have rendered',
  async ({ page }) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'note-click-target-lyric-row-test.poentaro',
          userFiles: { 'note-click-target-lyric-row-test.poentaro': src },
          bin: {},
          fileIds: {
            'note-click-target-lyric-row-test.poentaro':
              'note-click-target-lyric-row-test-id-001',
          },
        }),
      )
    }, source)
    await page.goto('/')

    await page.waitForSelector('[data-testid="play-measure-button"]', {
      timeout: 15_000,
    })
    await page.waitForSelector(tagSelector('measure', { index: 0 }), {
      timeout: 10_000,
    })
    await expect(page.locator(tagSelector('lyric'))).toHaveCount(4, {
      timeout: 10_000,
    })
  },
)

Then(
  "note 0's click-target rect ends at or above its lyric row's top edge",
  async ({ page }) => {
    const noteClickRect = page
      .locator(tagSelector('note', { noteId: 0 }))
      .locator(rectVariantSelector('note-click-target'))
    const lyricRect = page
      .locator(tagSelector('lyric', { noteId: 0 }))
      .locator('rect')

    const noteBox = await stableBoundingBox(noteClickRect)
    const lyricBox = await stableBoundingBox(lyricRect)
    expect(noteBox).not.toBeNull()
    expect(lyricBox).not.toBeNull()
    if (!noteBox || !lyricBox) return

    // The note's own click-target rect must end at or above the lyric row's
    // top edge — it must never extend down into (let alone past) the lyric
    // row it sits above.
    expect(noteBox.y + noteBox.height).toBeLessThanOrEqual(lyricBox.y + 0.5)
  },
)
