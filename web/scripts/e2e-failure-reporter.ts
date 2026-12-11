import { writeFileSync } from 'node:fs'
import { relative } from 'node:path'
import type { FullResult, Reporter, Suite } from '@playwright/test/reporter'
import artifactConfig from '../e2e/artifactConfig.json' with { type: 'json' }

export default class E2eFailureReporter implements Reporter {
  private root: Suite | undefined

  onBegin(_config: unknown, root: Suite): void {
    this.root = root
  }

  onEnd(_result: FullResult): void {
    const file = process.env[artifactConfig.failureReportEnv]
    if (!file || !this.root) return

    const failures = this.root
      .allTests()
      .filter((test) => test.outcome() === 'unexpected')
      .map(
        (test) =>
          `${relative(process.cwd(), test.location.file)}: ${test.title}`,
      )
    writeFileSync(file, JSON.stringify(failures))
  }
}
