import { ChevronLeftIcon, ChevronRightIcon } from '@radix-ui/react-icons'
import { useMemo, useState } from 'react'
import { poentaroWasm } from '../poentaroWasm'
import { renderSvgDocument } from './PreviewSvgRenderer'
import type { usePitchKeyboard } from './usePitchKeyboard'

interface PitchKeyboardLegendProps {
  keyboard: ReturnType<typeof usePitchKeyboard>
  onResume: () => void
}

export function PitchKeyboardLegend({
  keyboard,
  onResume,
}: PitchKeyboardLegendProps) {
  const [slideDirection, setSlideDirection] = useState<'left' | 'right'>()
  const keys = useMemo(
    () =>
      Object.entries(keyboard.keys).map(([key, pitch], index) => {
        const { document, label } = poentaroWasm().renderPitchKey(pitch)
        return { key, label, glyph: renderSvgDocument(document, index) }
      }),
    [keyboard.keys],
  )

  return (
    <div className="score-input-keyboard-row">
      <button
        type="button"
        className="preview-export-btn"
        aria-label="Shift keyboard down one scale degree"
        title="Shift keyboard down one scale degree"
        disabled={!keyboard.canShiftDown}
        onClick={() => {
          setSlideDirection('left')
          keyboard.shiftBy(-1)
          onResume()
        }}
      >
        <ChevronLeftIcon aria-hidden="true" />
      </button>
      <ul
        className="score-input-keyboard"
        data-slide-direction={slideDirection}
      >
        {keys.map(({ key, label, glyph }) => (
          <li key={key}>
            <kbd>{key.toUpperCase()}</kbd>
            <span
              key={label}
              className="score-input-key-glyph"
              role="img"
              aria-label={label}
            >
              {glyph}
            </span>
          </li>
        ))}
      </ul>
      <button
        type="button"
        className="preview-export-btn"
        aria-label="Shift keyboard up one scale degree"
        title="Shift keyboard up one scale degree"
        disabled={!keyboard.canShiftUp}
        onClick={() => {
          setSlideDirection('right')
          keyboard.shiftBy(1)
          onResume()
        }}
      >
        <ChevronRightIcon aria-hidden="true" />
      </button>
    </div>
  )
}
