import { expect } from '@playwright/test'
import {
  rectVariantSelector,
  SECTION_SELECTED_ATTRIBUTE,
  tagSelector,
} from '../../../src/dataAttributes'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { previewTarget } from '../../previewTargets'
import {
  pickScoreNavigationLabel,
  scoreNavigationTrigger,
} from '../../scoreNavigationHelpers'
import { Given, Then, When } from './fixtures'

/**
 * Source with two sections (A and B), each containing two measures.
 *
 * Lines (1-based):
 *   6:  time=4/4 key=C4 bpm=120 label="A"       ← view-zone directive
 *   7:  1 2 3 4                                   ← measure 0
 *   8:  (blank)
 *   9:  5 6 7 1'                                 ← measure 1
 *   10: (blank)
 *   11: label="B"                                ← view-zone directive
 *   12: 1' 7 6 5                                 ← measure 2
 *   13: (blank)
 *   14: 4 3 2 1                                  ← measure 3
 */
const source = [
  'metadata { title "test" },',
  '',
  'parts ["M": notes],',
  '',
  'score """',
  '    time=4/4 key=C4 bpm=120 label="A"',
  '    [M] 1 2 3 4',
  '',
  "    [M] 5 6 7 1'",
  '',
  '    label="B"',
  "    [M] 1' 7 6 5",
  '',
  '    [M] 4 3 2 1',
  '    """,',
].join('\n')

// Read the live Monaco selection off the `monaco` global that
// `@monaco-editor/react`'s loader exposes on `window`, rather than trusting
// only the `selected-measure-range` testid — this confirms the editor's
// actual highlighted text spans the clicked section's lines, not just that
// the app's internal state was updated.
async function getEditorSelection(page: import('@playwright/test').Page) {
  return page.evaluate(() => {
    const monacoApi = (
      window as unknown as { monaco: typeof import('monaco-editor') }
    ).monaco
    const selection = monacoApi.editor.getEditors()[0]?.getSelection()
    if (!selection) return null
    return {
      startLineNumber: selection.startLineNumber,
      endLineNumber: selection.endLineNumber,
    }
  })
}

Given(
  'a two-section source with sections {string} and {string} is loaded',
  async ({ page }, _sectionA: string, _sectionB: string) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'section-test.poentaro',
          userFiles: { 'section-test.poentaro': src },
          bin: {},
          fileIds: { 'section-test.poentaro': crypto.randomUUID() },
        }),
      )
    }, source)

    await page.goto('/')

    // The Sections picker appears once the worker has processed the source and returned measureSpans.
    await scoreNavigationTrigger(page).waitFor({ timeout: 15_000 })
    await waitForAssetLoadingBannerGone(page)
  },
)

When(
  'I click the section jump button labeled {string}',
  async ({ page }, label: string) => {
    await pickScoreNavigationLabel(page, label)
  },
)

// Anchors an ordinary click-and-click 'measure' gesture (see
// `previewClickHandler.ts`'s `handleAnchorClick`) by clicking a bar line, so
// the next step's section label click lands while `anchorStateRef` is still
// non-null — reproducing the "section label click swallowed as this
// gesture's second click" regression instead of the always-idle state every
// other scenario here starts from. (A note click would anchor the same way,
// but this fixture's part uses the bare "M = notes"/unprefixed-line shorthand,
// which renders no individual note click targets — bar lines always get
// one regardless.)
When('I click a bar line in the SVG preview', async ({ page }) => {
  const barLine = previewTarget(page, 'bar-line-click-target').first()
  await barLine.toHaveCount(1, { timeout: 15_000 })
  await barLine.click()
})

When(
  'I click the section label {string} in the SVG preview',
  async ({ page }, label: string) => {
    // Section labels are also rendered inside the SVG preview itself (as a
    // `<g data-tag="section-label" data-section-label="…">` group) and are
    // clickable there via the same onMouseDown -> elementFromPoint lookup
    // that backs the button toolbar. Cover that path separately, since it
    // goes through a different DOM element than the Sections picker.
    const svgLabel = page
      .locator(`.preview-pages g${tagSelector('section-label', { label })}`)
      .first()
    await svgLabel.waitFor({ timeout: 15_000 })
    await svgLabel.click()
  },
)

Then('the Monaco editor gains focus', async ({ page }) => {
  // Monaco's focus() is asynchronous in some browsers; wait a tick.
  await page.waitForFunction(
    () => document.activeElement?.closest('.monaco-editor') !== null,
    { timeout: 2_000 },
  )
})

Then(
  'the section jump selected measure range is {string}',
  async ({ page }, range: string) => {
    // The hidden span reflects selectedMeasureRange after debounce + worker round-trip.
    await expect(page.getByTestId('selected-measure-range')).toHaveText(range, {
      timeout: 3_000,
    })
  },
)

Then(
  'the section jump Monaco selection spans lines {int} to {int}',
  async ({ page }, startLine: number, endLine: number) => {
    await expect
      .poll(() => getEditorSelection(page), { timeout: 3_000 })
      .toEqual({ startLineNumber: startLine, endLineNumber: endLine })
  },
)

Then(
  'only the eight notes in section B are range-selected',
  async ({ page }) => {
    const selectedNotes = page.locator(
      `.preview-pages [data-note-range-selected] > ${rectVariantSelector('note-click-target')}`,
    )
    await expect(selectedNotes).toHaveCount(8)
    const noteTargets = previewTarget(page, 'note-click-target')
    for (let index = 8; index < 16; index++) {
      await noteTargets.nth(index).expectLit('data-note-range-selected')
    }
  },
)

Then(
  'the preview section label {string} is selected',
  async ({ page }, label: string) => {
    await page.mouse.move(0, 0)
    const selected = page
      .locator(`.preview-pages g${tagSelector('section-label', { label })}`)
      .first()
    await expect(selected).toHaveAttribute(SECTION_SELECTED_ATTRIBUTE, '')
    const other = page
      .locator(
        `.preview-pages g${tagSelector('section-label', { label: 'A' })}`,
      )
      .first()
    await expect(other).not.toHaveAttribute(SECTION_SELECTED_ATTRIBUTE)
  },
)
