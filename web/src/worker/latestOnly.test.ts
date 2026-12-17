import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { latestOnly } from './latestOnly'

describe('latestOnly', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('runs only the newest of the requests that arrive together', () => {
    const run = vi.fn()
    const { request } = latestOnly(run)
    request(1)
    request(2)
    vi.runAllTimers()
    expect(run.mock.calls).toEqual([[2]])
  })

  it('runs the newest finished request again', () => {
    const run = vi.fn()
    const { request, rerunLatest } = latestOnly(run)
    request(1)
    vi.runAllTimers()
    rerunLatest()
    vi.runAllTimers()
    expect(run.mock.calls).toEqual([[1], [1]])
  })

  it('leaves a waiting request in place when asked to run again', () => {
    const run = vi.fn()
    const { request, rerunLatest } = latestOnly(run)
    request(1)
    vi.runAllTimers()
    request(2)
    rerunLatest()
    vi.runAllTimers()
    expect(run.mock.calls).toEqual([[1], [2]])
  })

  it('has nothing to run again before the first request', () => {
    const run = vi.fn()
    latestOnly(run).rerunLatest()
    vi.runAllTimers()
    expect(run).not.toHaveBeenCalled()
  })
})
