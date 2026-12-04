import { ChevronLeftIcon, ChevronRightIcon } from '@radix-ui/react-icons'
import { type CSSProperties, useMemo, useState } from 'react'
import * as R from 'remeda'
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
  // Rows are set in by half keys, so the grid counts half-key columns and
  // every key spans two.
  const rows = useMemo(
    () =>
      keyboard.rows.map(({ indentHalfKeys, keys }) => ({
        end: indentHalfKeys + keys.length * 2,
        keys: keys.map(({ key, pitch }, keyIndex) => {
          const { document, label } = poentaroWasm().renderPitchKey(pitch)
          return {
            key,
            pitch,
            label,
            column: indentHalfKeys + keyIndex * 2 + 1,
            glyph: renderSvgDocument(document, keyIndex),
          }
        }),
      })),
    [keyboard.rows],
  )
  const halfColumns =
    R.firstBy(
      rows.map(({ end }) => end),
      [R.identity(), 'desc'],
    ) ?? 0

  return (
    <div className="score-input-keyboard-row">
      <button
        type="button"
        className="preview-export-btn"
        aria-label="Shift keyboard up one whole tone"
        title="Shift keyboard up one whole tone"
        disabled={!keyboard.canShiftUp}
        onClick={() => {
          setSlideDirection('right')
          keyboard.shiftBy(1)
          onResume()
        }}
      >
        <ChevronLeftIcon aria-hidden="true" />
      </button>
      <div
        className="score-input-keyboard"
        data-slide-direction={slideDirection}
        style={{ '--pitch-key-half-columns': halfColumns } as CSSProperties}
      >
        {rows.map(({ keys }, rowIndex) => (
          <ul key={keys[0]?.key} className="score-input-keyboard-keys">
            {keys.map(({ key, pitch, label, column, glyph }) => (
              <li
                key={key}
                style={{
                  gridRow: rowIndex + 1,
                  gridColumn: `${column} / span 2`,
                }}
              >
                <button
                  type="button"
                  className="score-input-pitch-key"
                  data-accidental={pitch.accidental}
                  aria-label={`Preview ${label} (${key.toUpperCase()})`}
                  onClick={() => onPreview(pitch)}
                >
                  <span
                    key={`face ${label}`}
                    className="score-input-key-face"
                    aria-hidden="true"
                  />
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
        ))}
      </div>
      <button
        type="button"
        className="preview-export-btn"
        aria-label="Shift keyboard down one whole tone"
        title="Shift keyboard down one whole tone"
        disabled={!keyboard.canShiftDown}
        onClick={() => {
          setSlideDirection('left')
          keyboard.shiftBy(-1)
          onResume()
        }}
      >
        <ChevronRightIcon aria-hidden="true" />
      </button>
    </div>
  )
}
