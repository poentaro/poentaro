import { describe, expect, it } from 'vitest'
import type { PageLayout } from '../poentaroWasm'
import { type RenderInputs, RenderResultCache } from './renderResultCache'

function inputs(widthPx: number, source = 'score'): RenderInputs {
  const pageLayout: PageLayout = { tag: 'continuous', val: { widthPx } }
  return {
    source,
    visibility: {
      hiddenParts: [],
      soloedParts: [],
    },
    notation: 'numbered',
    pageLayout,
    scoreOrder: 'expanded',
  }
}

function rendered(label: string) {
  return {
    documents: [],
    diagnostics: [],
    diagnosticViewZones: [],
    label,
  }
}

describe('RenderResultCache', () => {
  it('keeps an answer under what its request rendered', () => {
    const cache = new RenderResultCache()
    cache.request(1, inputs(710))
    cache.store(1, rendered('narrow'))
    expect(cache.get(inputs(710))).toMatchObject({ label: 'narrow' })
    expect(cache.get(inputs(1420))).toBeUndefined()
    expect(cache.get(inputs(710, 'edited'))).toBeUndefined()
  })

  it('ignores answers to requests it was never told about', () => {
    const cache = new RenderResultCache()
    cache.store(7, rendered('stray'))
    expect(cache.get(inputs(710))).toBeUndefined()
  })

  it('forgets the oldest render beyond three', () => {
    const cache = new RenderResultCache()
    ;[100, 200, 300, 400].forEach((width, i) => {
      cache.request(i, inputs(width))
      cache.store(i, rendered(String(width)))
    })
    expect(cache.get(inputs(100))).toBeUndefined()
    expect(cache.get(inputs(400))).toMatchObject({ label: '400' })
  })
})

describe('RenderResultCache.clear', () => {
  it('forgets kept renders and the answers still awaited', () => {
    const cache = new RenderResultCache()
    cache.request(1, inputs(710))
    cache.store(1, rendered('kept'))
    cache.request(2, inputs(1420))
    cache.clear()
    cache.store(2, rendered('late'))
    expect(cache.get(inputs(710))).toBeUndefined()
    expect(cache.get(inputs(1420))).toBeUndefined()
  })
})
