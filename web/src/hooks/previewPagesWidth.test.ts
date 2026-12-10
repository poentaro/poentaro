import { describe, expect, it } from 'vitest'
import { pagesWidthIn } from './previewPagesWidth'

const shown = { editorHidden: false, fullscreen: false }
const hidden = { editorHidden: true, fullscreen: false }
const fullscreen = { editorHidden: false, fullscreen: true }

describe('pagesWidthIn', () => {
  it('keeps the measured width in the panes it was measured in', () => {
    expect(pagesWidthIn({ ...shown, widthPx: 710 }, shown, 711)).toBe(710)
  })

  it('adds the editor width when the editor hides', () => {
    expect(pagesWidthIn({ ...shown, widthPx: 710 }, hidden, 711.5)).toBe(1421)
  })

  it('takes the editor width back when the editor shows', () => {
    expect(pagesWidthIn({ ...hidden, widthPx: 1421 }, shown, 711)).toBe(710)
  })

  it('cannot tell before the editor width is known', () => {
    expect(pagesWidthIn({ ...shown, widthPx: 710 }, hidden, 0)).toBeNull()
  })

  it('cannot tell across fullscreen', () => {
    expect(pagesWidthIn({ ...shown, widthPx: 710 }, fullscreen, 711)).toBeNull()
    expect(
      pagesWidthIn({ ...fullscreen, widthPx: 1420 }, shown, 711),
    ).toBeNull()
  })

  it('ignores the editor inside fullscreen, which hides it anyway', () => {
    expect(
      pagesWidthIn(
        { ...fullscreen, widthPx: 1420 },
        { editorHidden: true, fullscreen: true },
        711,
      ),
    ).toBe(1420)
  })
})
