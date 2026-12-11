import { appendFileSync } from 'node:fs'
import { basename } from 'node:path'
import type { Page } from '@playwright/test'
import artifactConfig from './artifactConfig.json' with { type: 'json' }

const pending = new WeakMap<Page, () => Promise<void>>()

// Some scenarios close the tab as part of the behavior under test.
export async function finishImpact(page: Page) {
  const finish = pending.get(page)
  pending.delete(page)
  if (finish && !page.isClosed()) await finish()
}

export async function recordImpact(
  page: Page,
  featureUri: string,
  run: () => Promise<void>,
) {
  const output = process.env[artifactConfig.coverageFileEnv]
  if (!output) {
    await run()
    return
  }

  // Collect V8 function counters directly. Playwright's coverage API also
  // retrieves every script's source, which this map never reads.
  const session = await page.context().newCDPSession(page)
  await session.send('Profiler.enable')
  await session.send('Profiler.startPreciseCoverage', { callCount: true })
  pending.set(page, async () => {
    const { result: coverage } = await session.send(
      'Profiler.takePreciseCoverage',
    )
    await session.send('Profiler.stopPreciseCoverage')
    await session.detach()
    const files = new Set<string>()
    for (const script of coverage) {
      if (!URL.canParse(script.url)) continue
      const url = new URL(script.url)
      if (url.hostname !== 'localhost' || !url.pathname.startsWith('/src/')) {
        continue
      }
      // Vite eagerly initializes imported modules. Count a JS module when
      // the scenario executes one of its functions beyond initialization.
      // Vite serves CSS as scripts whose top-level code injects the stylesheet.
      const functions = url.pathname.endsWith('.css')
        ? script.functions
        : script.functions.slice(1)
      const executed = functions.some((fn) =>
        fn.ranges.some((range) => range.count > 0),
      )
      if (executed) files.add(`web${decodeURI(url.pathname)}`)
    }
    const feature = basename(featureUri, '.feature')
    appendFileSync(output, `${JSON.stringify({ [feature]: [...files] })}\n`)
  })
  try {
    await run()
  } finally {
    await finishImpact(page)
  }
}
