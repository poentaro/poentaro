import { describe, expect, it } from 'vitest'
import { scrollDistanceToShowMost } from './playbackCursorReveal'

const view = { start: 100, end: 200 }
const span = (start: number, end: number) => ({ start, end })

describe('scrollDistanceToShowMost', () => {
  it('stays still when every span shows', () => {
    expect(
      scrollDistanceToShowMost([span(100, 120), span(180, 200)], view),
    ).toBe(0)
  })

  it('centers all the spans when only the first one shows', () => {
    expect(
      scrollDistanceToShowMost([span(170, 190), span(230, 250)], view),
    ).toBe(60)
  })

  it('shows the most spans it can when they do not all fit', () => {
    const spans = [span(0, 20), span(300, 320), span(340, 360), span(380, 400)]
    expect(scrollDistanceToShowMost(spans, view)).toBe(200)
  })

  it('stays still when a scroll would only swap which spans show', () => {
    const spans = [span(110, 130), span(170, 190), span(250, 270)]
    expect(scrollDistanceToShowMost(spans, view)).toBe(0)
  })

  it('shows the beginning of a span longer than the view', () => {
    expect(scrollDistanceToShowMost([span(300, 900)], view)).toBe(200)
  })

  it('stays still with no spans', () => {
    expect(scrollDistanceToShowMost([], view)).toBe(0)
  })
})
