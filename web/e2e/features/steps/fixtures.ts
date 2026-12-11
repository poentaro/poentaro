import { test as base, createBdd } from 'playwright-bdd'
import { PREVIEW_VIEW_STORAGE_KEY } from '../../../src/hooks/usePreviewLayout'
import { focusEditor, typeAtEditorEnd } from '../../fileSwitcherHelpers'
import { recordImpact } from '../../recordImpact'

/** Scenarios that check the preview's default view leave it unchosen. */
const DEFAULT_VIEW_TAG = '@default-preview-view'

export const test = base.extend<{
  focusEditor: () => Promise<void>
  typeAtEditorEnd: (text: string) => Promise<void>
}>({
  // The preview opens in Screen view, which shows one page at a time. Most
  // scenarios check notes across the whole score, so they start in A4 view,
  // where every page shows, unless a scenario chose a view itself.
  page: async ({ page, $tags, $bddContext }, use) => {
    if (!$tags.includes(DEFAULT_VIEW_TAG)) {
      await page.addInitScript((key) => {
        if (localStorage.getItem(key) === null)
          localStorage.setItem(key, 'pages')
      }, PREVIEW_VIEW_STORAGE_KEY)
    }
    await recordImpact(page, $bddContext.featureUri, () => use(page))
  },
  focusEditor: async ({ page }, use) => {
    await use(() => focusEditor(page))
  },
  typeAtEditorEnd: async ({ page }, use) => {
    await use((text: string) => typeAtEditorEnd(page, text))
  },
})

export const { Given, When, Then, AfterScenario, BeforeScenario } =
  createBdd(test)
