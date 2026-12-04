import { ChevronLeftIcon, ChevronRightIcon } from '@radix-ui/react-icons'
import { useMemo, useState } from 'react'
import { poentaroWasm, type ReentryPitch } from '../poentaroWasm'
import { renderSvgDocument } from './PreviewSvgRenderer'
import type { usePitchKeyboard } from './usePitchKeyboard'

interface PitchKeyboardLegendProps {
  keyboard: ReturnType<typeof usePitchKeyboard>
  onPreview: (pitch: ReentryPitch) => void
  onResume: () => void
}

export function PitchKeyboardLegend({
  keyboard,
  onPreview,
  onResume,
}: PitchKeyboardLegendProps) {
  const [slideDirection, setSlideDirection] = useState<'left' | 'right'>()
  const keys = useMemo(
    () =>
      Object.entries(keyboard.keys).map(([key, pitch], index) => {
        const { document, label } = poentaroWasm().renderPitchKey(pitch)
        return { key, pitch, label, glyph: renderSvgDocument(document, index) }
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
        {keys.map(({ key, pitch, label, glyph }) => (
          <li key={key}>
            <button
              type="button"
              className="score-input-pitch-key"
              aria-label={`Preview ${label} (${key.toUpperCase()})`}
              onClick={() => onPreview(pitch)}
            >
              <kbd>{key.toUpperCase()}</kbd>
              <span
                key={label}
                className="score-input-key-glyph"
                aria-hidden="true"
              >
                {glyph}
              </span>
            </button>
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
