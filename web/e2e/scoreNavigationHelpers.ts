import type { Page } from '@playwright/test'

/** The Sequence or Sections dropdown in the preview toolbar. Its name is
 * the kind alone until an entry is selected, then `Sequence: Chorus`. */
export function scoreNavigationTrigger(page: Page) {
  return page
    .getByRole('toolbar', { name: 'Preview', exact: true })
    .getByRole('button', { name: /^(Sequence|Sections)(:|$)/ })
}

/** The open dropdown's entries, in playback order. */
export function scoreNavigationEntries(page: Page) {
  return page.getByRole('menuitem')
}

/** Opens the dropdown and returns its entries' labels. Closes it again. */
export async function scoreNavigationLabels(page: Page) {
  await scoreNavigationTrigger(page).click()
  const labels = await scoreNavigationEntries(page).evaluateAll((items) =>
    items.map((item) => item.textContent?.trim() ?? ''),
  )
  await page.keyboard.press('Escape')
  return labels
}

/** Selects the entry at `index` (0-based, playback order). */
export async function pickScoreNavigationEntry(page: Page, index: number) {
  await scoreNavigationTrigger(page).click()
  await scoreNavigationEntries(page).nth(index).click()
}

/** Selects the first entry labeled exactly `label`. */
export async function pickScoreNavigationLabel(page: Page, label: string) {
  await scoreNavigationTrigger(page).click()
  const entries = scoreNavigationEntries(page)
  const labels = await entries.evaluateAll((items) =>
    items.map((item) => item.textContent?.trim() ?? ''),
  )
  await entries.nth(labels.indexOf(label)).click()
}
