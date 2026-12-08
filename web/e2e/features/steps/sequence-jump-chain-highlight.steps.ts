import { expect } from '@playwright/test'
import { STAFF_MEASURE_HIGHLIGHT_TEST_ID } from '../../../src/components/previewStaffMeasures'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { previewTarget } from '../../previewTargets'
import { stableBoundingBox } from '../../rangeSelectHelpers'
import { Given, Then, When } from './fixtures'

const SOURCE = [
  'metadata { title "test" },',
  '',
  'parts ["Melody" [M]: notes],',
  '',
  'sequence ["A", "B", "C", "A"],',
  '',
  'score """',
  '    time=4/4 key=C4 bpm=120 label="A"',
  '    [M] 1 2 3 4',
  '',
  '    label="B"',
  "    [M] 5 6 7 1'",
  '',
  '    label="C"',
  "    [M] 1' 7 6 5",
  '    """,',
].join('\n')

async function getEditorSelections(page: import('@playwright/test').Page) {
  return page.evaluate(() => {
    const monacoApi = (
      window as unknown as { monaco: typeof import('monaco-editor') }
    ).monaco
    const selections = monacoApi.editor.getEditors()[0]?.getSelections() ?? []
    return selections.map((s) => ({
      startLineNumber: s.startLineNumber,
      endLineNumber: s.endLineNumber,
    }))
  })
}

// Both toolbars render `button.section-jump-btn` inside their own
// `[role="toolbar"]`; SequenceJumpToolbar mounts second.
function sequenceToolbarButtons(page: import('@playwright/test').Page) {
  return page
    .locator('[role="toolbar"]')
    .nth(1)
    .locator('button.section-jump-btn')
}

Given(
  'a sequence chain {string} over sections {string}, {string}, {string} is seeded for chain highlight',
  async (
    { page },
    _chain: string,
    _sectionA: string,
    _sectionB: string,
    _sectionC: string,
  ) => {
    await page.addInitScript((src) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'sequence-chain-highlight-test.poentaro',
          userFiles: { 'sequence-chain-highlight-test.poentaro': src },
          bin: {},
          fileIds: {
            'sequence-chain-highlight-test.poentaro': crypto.randomUUID(),
          },
        }),
      )
    }, SOURCE)
  },
)

When(
  'the app loads with the chain-highlight sequence toolbar ready',
  async ({ page }) => {
    await page.goto('/')
    // Four sequence entries: "A", "B", "C", "A" (the repeat).
    await expect(sequenceToolbarButtons(page)).toHaveCount(4, {
      timeout: 15_000,
    })
    await waitForAssetLoadingBannerGone(page)
    // The toolbar can render before Monaco mounts (it comes from the worker's
    // parse); a drag before then selects nothing in the editor.
    await page.waitForFunction(
      () =>
        (
          window as unknown as { monaco?: typeof import('monaco-editor') }
        ).monaco?.editor
          .getEditors()[0]
          ?.getModel()
          ?.getLineCount() === 16,
      undefined,
      { timeout: 30_000 },
    )
  },
)

When(
  'I drag from the {string} sequence entry to the repeated {string} sequence entry',
  async ({ page }, _from: string, _to: string) => {
    const buttons = sequenceToolbarButtons(page)

    // Drag from the "C" button (index 2) to the second "A" button (index 3,
    // the repeat).
    await buttons.nth(2).hover()
    await page.mouse.down()
    await buttons.nth(3).hover()
    await page.mouse.up()
  },
)

Then(
  'the editor selects exactly {string} and the repeated {string} as disjoint ranges',
  async ({ page }, _first: string, _second: string) => {
    await expect
      .poll(() => getEditorSelections(page), { timeout: 3_000 })
      .toEqual([
        { startLineNumber: 14, endLineNumber: 15 }, // "C" only
        { startLineNumber: 8, endLineNumber: 9 }, // "A" only (the repeat resolves to the same written lines)
      ])
  },
)

Then(
  'the preview highlights exactly the {string} and {string} measures, excluding {string}',
  async ({ page }, _first: string, _second: string, _excluded: string) => {
    const highlightRects = page.locator(
      '.preview-page [data-testid="measure-highlight"]',
    )
    await expect(highlightRects).toHaveCount(2, { timeout: 3_000 })

    const measureBox = async (measureIndex: number) =>
      stableBoundingBox(
        previewTarget(page, 'measure-click-target', {
          index: measureIndex,
        }).first(),
      )

    const cBox = await measureBox(2)
    const aBox = await measureBox(0)
    const bBox = await measureBox(1)
    if (!cBox || !aBox || !bBox) {
      throw new Error('Could not get bounding boxes for the measures.')
    }

    const highlightBoxes = await highlightRects.evaluateAll((rects) =>
      rects.map((r) => r.getBoundingClientRect()),
    )

    const matchesBox = (
      highlight: { x: number; y: number },
      target: { x: number; y: number },
    ) =>
      Math.abs(highlight.x - target.x) < 5 &&
      Math.abs(highlight.y - target.y) < 5

    expect(highlightBoxes.some((h) => matchesBox(h, cBox))).toBe(true)
    expect(highlightBoxes.some((h) => matchesBox(h, aBox))).toBe(true)
    expect(highlightBoxes.some((h) => matchesBox(h, bBox))).toBe(false)
  },
)

When(
  'the chain-highlight preview opens in Expanded order with {string} notation',
  async ({ page }, notation: 'Numbered' | 'Violin') => {
    await expect(
      page.getByRole('button', { name: 'Score order: Expanded' }),
    ).toBeVisible()
    if (notation === 'Violin') {
      await page.getByTestId('notation-toggle').click()
      await page.getByRole('menuitem', { name: /Violin/ }).click()
      await expect(
        page.locator('[data-testid="staff-page"] g.measure'),
      ).toHaveCount(4, { timeout: 30_000 })
    } else {
      await previewTarget(page, 'measure-click-target', {
        index: 0,
      }).toHaveCount(2)
    }
  },
)

When(
  'I click the final sequence entry in the chain-highlight toolbar',
  async ({ page }) => {
    await sequenceToolbarButtons(page).last().click()
  },
)

Then(
  'only the final occurrence of {string} is highlighted in the chain-highlight {string} preview',
  async ({ page }, _label: string, notation: 'Numbered' | 'Violin') => {
    if (notation === 'Violin') {
      await expect(
        page.getByTestId(STAFF_MEASURE_HIGHLIGHT_TEST_ID),
      ).toHaveCount(1)
      await expect(
        page
          .locator('[data-testid="staff-page"] g.measure')
          .last()
          .getByTestId(STAFF_MEASURE_HIGHLIGHT_TEST_ID),
      ).toHaveCount(1)
      return
    }

    const repeatedMeasure = previewTarget(page, 'measure-click-target', {
      index: 0,
    }).last()
    const highlight = page.getByTestId('measure-highlight')
    await expect(highlight).toHaveCount(1)
    await expect
      .poll(async () => {
        const rect = await highlight.boundingBox()
        const measure = await repeatedMeasure.boundingBox()
        return rect && measure ? Math.abs(rect.y - measure.y) : Infinity
      })
      .toBeLessThan(5)
  },
)

When(
  'I switch the chain-highlight preview to Written order',
  async ({ page }) => {
    await page.getByRole('button', { name: 'Score order: Expanded' }).click()
    await page.getByRole('menuitem', { name: 'Written', exact: true }).click()
    await previewTarget(page, 'measure-click-target', { index: 0 }).toHaveCount(
      1,
    )
  },
)
