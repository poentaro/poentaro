import { useMemo, useState } from 'react'
import type { ReentryPitch } from '../poentaroWasm'
import { pitchKeys } from '../utils/scorePitchInput'

const storageKey = 'poentaro:pitch-keyboard:v1'
const degrees = Object.values(pitchKeys)
  .filter(({ octave }) => octave === 0)
  .map(({ degree }) => degree)
const octaveSize = degrees.length

function loadShift() {
  try {
    const stored = Number(localStorage.getItem(storageKey))
    if (Number.isInteger(stored) && Math.abs(stored) <= octaveSize)
      return stored
  } catch {
    // Use the default if storage is unavailable.
  }
  return 0
}

function transpose(pitch: ReentryPitch, shift: number): ReentryPitch {
  const position = degrees.indexOf(pitch.degree) + shift
  const octaveDelta = Math.floor(position / octaveSize)
  return {
    degree: degrees[position - octaveDelta * octaveSize] ?? pitch.degree,
    octave: pitch.octave + octaveDelta,
  }
}

export function usePitchKeyboard() {
  const [shift, setShift] = useState(loadShift)
  const keys = useMemo(
    () =>
      Object.fromEntries(
        Object.entries(pitchKeys).map(([key, pitch]) => [
          key,
          transpose(pitch, shift),
        ]),
      ),
    [shift],
  )

  const shiftBy = (direction: -1 | 1) => {
    const next = shift + direction
    if (Math.abs(next) > octaveSize) return
    setShift(next)
    try {
      localStorage.setItem(storageKey, String(next))
    } catch {
      // The calibration remains available in this dialog.
    }
  }

  return {
    keys,
    shiftBy,
    canShiftDown: shift > -octaveSize,
    canShiftUp: shift < octaveSize,
  }
}
