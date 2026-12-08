import { expect } from '@playwright/test'
import { rectVariantSelector } from '../../../src/dataAttributes'
import type { HitTargetRole } from '../../../src/poentaroWasm'
import { previewTarget } from '../../previewTargets'
import { Given, Then, When } from './fixtures'

const source = [
  'metadata { title "hit targets", max measures per system 48 },',
  '',
  'parts ["Melody" [M]: notes],',
  '',
  'score """',
  '[M] 1 2 3 4',
  '""",',
].join('\n')

const note = (page: import('@playwright/test').Page, nth: number) =>
  previewTarget(page, 'note-click-target', {
    sourcePartIndex: 0,
    noteId: nth - 1,
  })

Given('the hit-targets score with four notes is open', async ({ page }) => {
  await page.addInitScript((text) => {
    localStorage.setItem(
      'poentaro:files:v1',
      JSON.stringify({
        active: 'hit-targets.poentaro',
        userFiles: { 'hit-targets.poentaro': text },
        bin: {},
        fileIds: { 'hit-targets.poentaro': 'hit-targets-id-001' },
      }),
    )
  }, source)
  await page.goto('/')
  await previewTarget(page, 'note-click-target').toHaveCount(4, {
    timeout: 15_000,
  })
})

Then(
  'the preview has no {string} element',
  async ({ page }, role: HitTargetRole) => {
    await expect(
      page.locator(`.preview-page ${rectVariantSelector(role)}`),
    ).toHaveCount(0)
  },
)

When(
  'I click note {int} of the hit-targets score',
  async ({ page }, nth: number) => {
    await note(page, nth).click()
  },
)

Then(
  'note {int} of the hit-targets score is drawn as selected',
  async ({ page }, nth: number) => {
    await note(page, nth).expectLit('data-note-range-selected')
  },
)

Then(
  'note {int} of the hit-targets score is not drawn as selected',
  async ({ page }, nth: number) => {
    await note(page, nth).expectLit('data-note-range-selected', false)
  },
)

When(
  'I hover note {int} of the hit-targets score',
  async ({ page }, nth: number) => {
    await note(page, nth).hover()
  },
)

Then(
  'note {int} of the hit-targets score is drawn as hovered',
  async ({ page }, nth: number) => {
    await note(page, nth).expectLit('data-hovered')
  },
)

When('I move the pointer off the preview', async ({ page }) => {
  await page.mouse.move(0, 0)
})

Then('no note is drawn as hovered', async ({ page }) => {
  await expect(page.locator('[data-hit-overlay] [data-hovered]')).toHaveCount(0)
})
