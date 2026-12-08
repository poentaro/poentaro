import type { Page } from '@playwright/test'

export function partsTrigger(page: Page) {
  return page.getByRole('button', { name: 'Parts', exact: true })
}

export function partSetting(
  page: Page,
  setting: 'Show' | 'Solo',
  abbreviation: string,
) {
  return page.getByRole('menuitemcheckbox', {
    name: `${setting} ${abbreviation}`,
    exact: true,
  })
}

export async function withPartsMenu(page: Page, action: () => Promise<void>) {
  const trigger = partsTrigger(page)
  await trigger.press('Enter')
  try {
    await action()
  } finally {
    await page.keyboard.press('Escape')
  }
}

export async function togglePart(
  page: Page,
  setting: 'Show' | 'Solo',
  abbreviation: string,
) {
  await withPartsMenu(page, () =>
    partSetting(page, setting, abbreviation).click(),
  )
}
