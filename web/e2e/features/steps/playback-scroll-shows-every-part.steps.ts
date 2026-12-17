import { expect, type Page, test } from '@playwright/test'
import { PLAYBACK_CURSOR_FILL } from '../../../src/components/usePlaybackCursor'
import { rectVariantSelector, tagSelector } from '../../../src/dataAttributes'
import { Given, Then } from './fixtures'

/** Each part's pitch. They differ because identical parts in a measure merge
 * into one row. */
const PITCHES = ['1', '2', '3', '4', '5', '6', '7', "1'"]
const MOVING_PART = 3
const MEASURES = 4

// One measure per system, so every bar line moves the cursors to a new one.
const buildSource = (tied: boolean) =>
  [
    'metadata { title "playback scroll test", max measures per system 1 },',
    '',
    `parts [${PITCHES.map((_, i) => `"Part ${i + 1}" [P${i + 1}]: notes`).join(', ')}],`,
    '',
    'score """',
    '    bpm=120 key=C4 time=4/4',
    ...Array.from({ length: MEASURES }, (_, measure) => [
      ...PITCHES.map((pitch, i) => {
        const tie = measure < MEASURES - 1 ? '~' : ''
        const notes =
          tied && i !== MOVING_PART ? `${pitch}${tie}---` : `${pitch} 2 3 4`
        return `    [P${i + 1}] ${notes}`
      }),
      '',
    ]).flat(),
    '    """,',
  ].join('\n')

async function openScore(page: Page, source: string, height: number) {
  test.setTimeout(75_000)
  await page.setViewportSize({ width: 1280, height })
  await page.addInitScript((src) => {
    const name = 'playback-scroll.poentaro'
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: name,
        userFiles: { [name]: src },
        bin: {},
        fileIds: { [name]: crypto.randomUUID() },
      }),
    )
  }, source)
  await page.goto('/')
  await expect(page.locator('.preview-page')).toHaveCount(MEASURES, {
    timeout: 30_000,
  })
}

Given(
  'an 8-part score is open in a window {int} pixels tall',
  ({ page }, height: number) => openScore(page, buildSource(false), height),
)

Given(
  'an 8-part score with all parts but one tied throughout is open in a window {int} pixels tall',
  ({ page }, height: number) => openScore(page, buildSource(true), height),
)

/** Waits until playback reaches a system (1-based) with every part's cursor
 * lit, then counts the cursors that show in full there and the most the
 * preview has the height for. */
async function cursorsOnceReached(page: Page, system: number) {
  const cursorSelector = `${rectVariantSelector('playback-cursor-rect')}[fill="${PLAYBACK_CURSOR_FILL}"]`
  const handle = await page.waitForFunction(
    ({ index, selector, movingSelector, partCount }) => {
      const pages = document.querySelector('.preview-pages')
      const systemPage = document.querySelectorAll('.preview-page')[index]
      if (!pages || !systemPage?.querySelector(movingSelector)) return null
      const boxes = Array.from(systemPage.querySelectorAll(selector)).map(
        (rect) => rect.getBoundingClientRect(),
      )
      if (boxes.length !== partCount) return null
      const countFrom = (top: number) =>
        boxes.filter(
          (box) =>
            box.top >= top - 1 && box.bottom <= top + pages.clientHeight + 1,
        ).length
      return {
        shown: countFrom(pages.getBoundingClientRect().top),
        fit: Math.max(...boxes.map((box) => countFrom(box.top))),
      }
    },
    {
      index: system - 1,
      selector: cursorSelector,
      movingSelector: `${tagSelector('note', { sourcePartIndex: MOVING_PART })} ${cursorSelector}`,
      partCount: PITCHES.length,
    },
    { timeout: 20_000 },
  )
  const cursors = await handle.jsonValue()
  if (!cursors) throw new Error(`Playback never reached system ${system}.`)
  return cursors
}

Then(
  'playback reaches system {int} with all 8 cursors in view',
  async ({ page }, system: number) => {
    const { shown } = await cursorsOnceReached(page, system)
    expect(shown).toBe(PITCHES.length)
  },
)

Then(
  'playback reaches system {int} with as many cursors in view as fit',
  async ({ page }, system: number) => {
    const { shown, fit } = await cursorsOnceReached(page, system)
    expect(fit).toBeGreaterThan(1)
    expect(fit).toBeLessThan(PITCHES.length)
    expect(shown).toBe(fit)
  },
)
