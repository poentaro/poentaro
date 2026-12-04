import { expect } from '@playwright/test'
import { tagSelector } from '../../../src/dataAttributes'
import { Given, When } from './fixtures'

const source = [
  'metadata { title "Selection across parts" },',
  'parts ["Melody" [D]: notes, "Lyrics" [Dv]: lyrics [D], "Harmony" [V]: notes],',
  'preset "All rows" { hide resting parts: no },',
  'score """',
  '    [D] 0 0 0 0',
  '    [V] 3 4 5 6',
  '',
  '    [D] 6 5 3 1',
  '    [Dv] 春 風 山 海',
  '    [V] 1 2 3 4',
  '    """,',
].join('\n')

Given(
  'a score with lyrics follows a resting melody measure',
  async ({ page }) => {
    await page.addInitScript((source) => {
      localStorage.setItem(
        'poentaro:files:v1',
        JSON.stringify({
          active: 'selection.poentaro',
          userFiles: { 'selection.poentaro': source },
          bin: {},
          fileIds: { 'selection.poentaro': 'preset-measure-selection-fixture' },
        }),
      )
    }, source)
    await page.goto('/')
    await expect(page.locator(tagSelector('lyric', { noteId: 0 }))).toHaveCount(
      1,
    )
  },
)

When(
  'I show resting parts with the preset and select the sung measure in the editor',
  async ({ page }) => {
    await page.getByTestId('preset-menu').press('Enter')
    await page
      .getByRole('menuitem', { name: 'All rows', exact: true })
      .press('Enter')
    await expect(page.locator(tagSelector('lyric', { noteId: 4 }))).toHaveCount(
      1,
    )

    await page.evaluate(() => {
      const editor = window.monaco?.editor.getEditors()[0]
      const model = editor?.getModel()
      if (!editor || !model) throw new Error('Editor is not ready')
      editor.focus()
      editor.setSelection({
        startLineNumber: 8,
        startColumn: 1,
        endLineNumber: 10,
        endColumn: model.getLineMaxColumn(10),
      })
    })
  },
)
