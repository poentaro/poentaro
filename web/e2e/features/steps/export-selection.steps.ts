import { readFileSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'
import { focusEditor } from '../../fileSwitcherHelpers'
import { Given, Then, When } from './fixtures'

/** Four measures; measure 3 (line 10) has 4 notes. */
const SOURCE = [
  'metadata { title "Test" },',
  '',
  'parts ["Melody" [M]: notes],',
  '',
  'score """',
  '[M] 1 2 3 4',
  '',
  "[M] 5 6 7 1'",
  '',
  '[M] 3 4 5 6',
  '',
  '[M] 2 2 2 2',
  '""",',
].join('\n')

const MEASURE_LINES: Record<number, number> = { 1: 6, 2: 8, 3: 10, 4: 12 }

const downloads = new Map<Page, import('@playwright/test').Download>()

function exportMenuButton(page: Page) {
  return page.getByRole('button', { name: 'Export', exact: true })
}

function menuSection(page: Page, title: string) {
  return page.locator('.export-menu-section').filter({
    has: page.locator('.export-menu-section-title', {
      hasText: new RegExp(`^${title}$`),
    }),
  })
}

async function openExportMenu(page: Page) {
  const button = exportMenuButton(page)
  await expect(button).toBeEnabled({ timeout: 30_000 })
  await button.click()
}

/** Note-on events with a velocity, across every track of a MIDI file. */
function noteOnCount(bytes: Buffer): number {
  let count = 0
  let offset = 14
  while (offset < bytes.length) {
    const length = bytes.readUInt32BE(offset + 4)
    const end = offset + 8 + length
    let position = offset + 8
    let status = 0
    const variableLength = () => {
      let value = 0
      let byte = 0
      do {
        byte = bytes.readUInt8(position++)
        value = (value << 7) | (byte & 0x7f)
      } while (byte & 0x80)
      return value
    }
    while (position < end) {
      variableLength()
      if (bytes.readUInt8(position) & 0x80) status = bytes.readUInt8(position++)
      if (status === 0xff) {
        position++
        const skipped = variableLength()
        position += skipped
      } else if (status === 0xf0 || status === 0xf7) {
        const skipped = variableLength()
        position += skipped
      } else {
        const kind = status & 0xf0
        const dataLength = kind === 0xc0 || kind === 0xd0 ? 1 : 2
        if (kind === 0x90 && bytes.readUInt8(position + 1) > 0) count++
        position += dataLength
      }
    }
    offset = end
  }
  return count
}

Given(
  'the four-measure selection export source is loaded',
  async ({ page }) => {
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
    }, SOURCE)
    await page.goto('/')
    await page.waitForSelector('.monaco-editor .view-lines', {
      timeout: 15_000,
    })
    await page.waitForSelector('.preview-page', { timeout: 15_000 })
  },
)

Given(
  'the cursor is in measure {int}, as seen in export selection',
  async ({ page }, measure: number) => {
    await focusEditor(page)
    await page.keyboard.press('Control+g')
    await page.keyboard.type(String(MEASURE_LINES[measure]))
    await page.keyboard.press('Enter')
    await expect(page.locator('button.play-measure-btn')).toHaveText(
      new RegExp(`Measure ${measure}`),
      { timeout: 5_000 },
    )
  },
)

When(
  'I open the export menu, as seen in export selection',
  async ({ page }) => {
    await openExportMenu(page)
  },
)

Then(
  'the export menu has no section for selected measures',
  async ({ page }) => {
    await expect(
      page.locator('.export-menu-section-title', { hasText: 'Visible Parts' }),
    ).toHaveCount(0)
    await expect(
      page.locator('.export-menu-section-title', { hasText: /^Measures? / }),
    ).toHaveCount(0)
  },
)

Then(
  'the {string} section offers {string}',
  async ({ page }, title: string, formats: string) => {
    await expect(menuSection(page, title).getByRole('menuitem')).toHaveText(
      formats.split(', '),
    )
  },
)

When(
  'I export {string} from the {string} section and capture the download',
  async ({ page }, format: string, title: string) => {
    await openExportMenu(page)
    const item = menuSection(page, title).getByRole('menuitem', {
      name: format,
      exact: true,
    })
    await expect(item).toBeEnabled({ timeout: 30_000 })
    await item.click()
    const confirm = page.getByTestId('download-rename-confirm')
    await expect(confirm).toBeVisible({ timeout: 30_000 })
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      confirm.click(),
    ])
    downloads.set(page, download)
  },
)

When(
  'I choose {string} from the {string} section of the export menu',
  async ({ page }, format: string, title: string) => {
    await openExportMenu(page)
    const item = menuSection(page, title).getByRole('menuitem', {
      name: format,
      exact: true,
    })
    await expect(item).toBeEnabled({ timeout: 30_000 })
    await item.click()
  },
)

Then(
  'the downloaded selection is named {string}',
  async ({ page }, filename: string) => {
    expect(downloads.get(page)?.suggestedFilename()).toBe(filename)
  },
)

Then(
  'the downloaded MIDI plays {int} notes',
  async ({ page }, notes: number) => {
    const path = await downloads.get(page)?.path()
    if (!path) throw new Error('No MIDI was downloaded.')
    expect(noteOnCount(readFileSync(path))).toBe(notes)
  },
)
