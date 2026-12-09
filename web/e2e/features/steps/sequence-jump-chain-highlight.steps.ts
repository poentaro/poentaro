import { expect } from '@playwright/test'
import { STAFF_MEASURE_HIGHLIGHT_TEST_ID } from '../../../src/components/previewStaffMeasures'
import { waitForAssetLoadingBannerGone } from '../../assetLoadingHelpers'
import { previewTarget } from '../../previewTargets'
import {
  pickScoreNavigationEntry,
  scoreNavigationTrigger,
} from '../../scoreNavigationHelpers'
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
    // Sequence entries come from the worker's parse.
    await expect(scoreNavigationTrigger(page)).toBeVisible({ timeout: 15_000 })
    await waitForAssetLoadingBannerGone(page)
    // The toolbar can render before Monaco mounts (it comes from the worker's
    // parse); a pick before then selects nothing in the editor.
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
    await pickScoreNavigationEntry(page, 3)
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
