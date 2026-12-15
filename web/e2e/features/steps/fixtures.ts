import { test as base, createBdd } from 'playwright-bdd'
import { focusEditor, typeAtEditorEnd } from '../../fileSwitcherHelpers'
import { recordImpact } from '../../recordImpact'

export const test = base.extend<{
  focusEditor: () => Promise<void>
  typeAtEditorEnd: (text: string) => Promise<void>
}>({
  page: async ({ page, $bddContext }, use) => {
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
