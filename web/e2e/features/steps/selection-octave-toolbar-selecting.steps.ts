import { expect } from '@playwright/test'
import { previewTarget } from '../../previewTargets'
import { Given, When } from './fixtures'

const SINGLE_MEASURE_SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody": notes, "Bass": notes],',
  '',
  'score """',
  '    bpm=100 key=C4 time=4/4',
  '    [Melody] 1 2 3 4',
  '    [Bass] 5 6 7 1',
  '    """,',
].join('\n')

// A tied note whose continuation is written as a bare repeat atom (`_`),
// which repeats the previous note's pitch *and* octave with no digit or
// `'`/`,` marker of its own in the source — see `parse_repeat_unit`'s doc
// comment in the Rust parser. Regression coverage for the "octave up then
// down doesn't restore a tied note" bug.
const SINGLE_MEASURE_TIED_REPEAT_NOTE_SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody": notes],',
  '',
  'score """',
  '    (bpm=120 key=C4 time=4/4)',
  '    [Melody] 1~ _ 5 5',
  '    """,',
].join('\n')

// Same shape as `SINGLE_MEASURE_SOURCE`, but each part has a pair of
// adjacent same-pitch notes the "Tie/Untie" toolbar action can tie.
const SINGLE_MEASURE_REPEATED_PITCH_SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody": notes, "Bass": notes],',
  '',
  'score """',
  '    (bpm=120 key=C4 time=4/4)',
  '    [Melody] 1 3 3 4',
  '    [Bass] 5 5 7 1',
  '    """,',
].join('\n')

const TWO_MEASURE_SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody": notes],',
  '',
  'score """',
  '    (bpm=120 key=C4 time=4/4)',
  '    [Melody] 1 2 3 4',
  '',
  '    [Melody] 5 6 7 1',
  '    """,',
].join('\n')

// Same shape as `part-label-click-selects-notes.steps.ts`'s two-part
// click-test fixture (short `[M]`/`[H]` labels, generous
// `max_measures_per_system` so both measures land in one system, part index
// 0 is Melody) so the globally registered "I plain-click the Melody part
// label" step works unmodified here. Deliberately kept free of any `'`/`,`
// octave marker on input — every note is a bare digit — so the "octave up
// shifted everything" assertion can require `'` on every shifted note
// without also matching a marker that was already there before the click.
const TWO_MEASURE_CLICK_TEST_SOURCE = [
  'metadata { title "part label click test", max measures per system 48 },',
  '',
  'parts ["Melody" [M]: notes, "Harmony" [H]: notes],',
  '',
  'score """',
  '[M] 1 2',
  '[H] 5 6',
  '',
  '[M] 3 4',
  '[H] 7 1',
  '""",',
].join('\n')

async function loadSource(page: import('@playwright/test').Page, src: string) {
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
  }, src)
}

async function waitForEditor(page: import('@playwright/test').Page) {
  await page.waitForSelector('.monaco-editor .view-lines', { timeout: 30_000 })
}

Given('the single-measure melody-bass fixture is loaded', async ({ page }) => {
  await loadSource(page, SINGLE_MEASURE_SOURCE)
  await page.goto('/')
  await waitForEditor(page)
})

Given(
  'the single-measure repeated-pitch fixture is loaded',
  async ({ page }) => {
    await loadSource(page, SINGLE_MEASURE_REPEATED_PITCH_SOURCE)
    await page.goto('/')
    await waitForEditor(page)
  },
)

Given(
  'the single-measure tied-repeat-note fixture is loaded',
  async ({ page }) => {
    await loadSource(page, SINGLE_MEASURE_TIED_REPEAT_NOTE_SOURCE)
    await page.goto('/')
    await waitForEditor(page)
  },
)

Given('the two-measure melody fixture is loaded', async ({ page }) => {
  await loadSource(page, TWO_MEASURE_SOURCE)
  await page.goto('/')
  await waitForEditor(page)
})

Given(
  'the two-measure melody-harmony click-test fixture is loaded',
  async ({ page, focusEditor }) => {
    await page.addInitScript((source) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'part-label-click-test.poentaro',
          userFiles: { 'part-label-click-test.poentaro': source },
          bin: {},
          fileIds: {
            'part-label-click-test.poentaro': 'part-label-click-test-id-001',
          },
        }),
      )
    }, TWO_MEASURE_CLICK_TEST_SOURCE)
    await page.goto('/')
    await waitForEditor(page)
    await page.waitForSelector('[data-testid="play-measure-button"]', {
      timeout: 15_000,
    })
    await previewTarget(page, 'part-label-click-target', {
      sourcePartIndex: 1,
    }).waitFor({
      timeout: 10_000,
    })
    // Primes measureSpans (same priming dance the part-label-click specs
    // use) so the SVG has settled before the click step hit-tests it.
    await focusEditor()
    await page.keyboard.press('Control+g')
    await page.keyboard.type('7')
    await page.keyboard.press('Enter')
    await expect(page.locator('button.play-measure-btn')).toHaveText(
      /Measure/,
      { timeout: 5_000 },
    )
    await expect(
      page.locator('.preview-page [data-testid="measure-highlight"]').first(),
    ).toBeVisible({ timeout: 5_000 })
  },
)

// Sets the selection through the Monaco API rather than a mouse drag. These
// scenarios test what the octave buttons do with a selection, and a
// pixel-coordinate drag landed a character or more off under parallel CI
// load, so the wrong notes were shifted.
async function selectPreciselyBetween(
  page: import('@playwright/test').Page,
  startNeedle: string,
  endNeedle: string,
) {
  await page.evaluate(
    ({ startNeedle, endNeedle }) => {
      const ed = window.monaco?.editor.getEditors()[0]
      const model = ed?.getModel()
      const monacoApi = window.monaco
      if (!ed || !model || !monacoApi) throw new Error('editor not mounted')
      const text = model.getValue()
      const dataLinesStart = text.indexOf('[', text.indexOf('score """'))
      const startIndex = text.indexOf(startNeedle, dataLinesStart)
      const endIndex = text.indexOf(endNeedle, startIndex) + endNeedle.length
      const startPos = model.getPositionAt(startIndex)
      const endPos = model.getPositionAt(endIndex)
      ed.setSelection(
        new monacoApi.Selection(
          startPos.lineNumber,
          startPos.column,
          endPos.lineNumber,
          endPos.column,
        ),
      )
      ed.focus()
    },
    { startNeedle, endNeedle },
  )
}

When(
  'I precisely select from {string} to {string} spanning the two measures',
  async ({ page }, startNeedle: string, endNeedle: string) => {
    await selectPreciselyBetween(page, startNeedle, endNeedle)
  },
)

When(
  'I precisely select {string} on the Melody line',
  async ({ page }, text: string) => {
    await selectPreciselyBetween(page, text, text)
  },
)

When(
  'I precisely select from {string} on the Melody line to {string} on the Bass line',
  async ({ page }, startNeedle: string, endNeedle: string) => {
    await selectPreciselyBetween(page, startNeedle, endNeedle)
  },
)

When(
  'I precisely select the disjoint notes {string} in the first measure and {string} in the second',
  async ({ page }, firstNeedle: string, secondNeedle: string) => {
    // `handleEditorSelectionChange` derives the SVG highlight from
    // `noteSpans`, the async `listNoteSpans` worker round-trip, and only on
    // the next selection change. There's no DOM signal for it, so wait
    // before selecting.
    await page.waitForTimeout(1500)
    await page.evaluate(
      ({ firstNeedle, secondNeedle }) => {
        const ed = window.monaco?.editor.getEditors()[0]
        const model = ed?.getModel()
        const monacoApi = window.monaco
        if (!ed || !model || !monacoApi) throw new Error('editor not mounted')
        const text = model.getValue()
        const dataLinesStart = text.indexOf('[', text.indexOf('score """'))
        const firstIndex = text.indexOf(firstNeedle, dataLinesStart)
        const secondIndex = text.indexOf(
          secondNeedle,
          firstIndex + firstNeedle.length,
        )
        const toSelection = (index: number, needle: string) => {
          const startPos = model.getPositionAt(index)
          const endPos = model.getPositionAt(index + needle.length)
          return new monacoApi.Selection(
            startPos.lineNumber,
            startPos.column,
            endPos.lineNumber,
            endPos.column,
          )
        }
        ed.setSelections([
          toSelection(firstIndex, firstNeedle),
          toSelection(secondIndex, secondNeedle),
        ])
        ed.focus()
      },
      { firstNeedle, secondNeedle },
    )
  },
)

When(
  'I place the caret on the Melody line without selecting a range',
  async ({ page, focusEditor }) => {
    await focusEditor()
    await page.evaluate(() => {
      const ed = window.monaco?.editor.getEditors()[0]
      const model = ed?.getModel()
      if (!ed || !model) return
      const text = model.getValue()
      const pos = model.getPositionAt(text.indexOf('[Melody]'))
      ed.setPosition(pos)
    })
  },
)
