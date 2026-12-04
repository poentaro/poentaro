import { useMemo, useState } from 'react'
import { poentaroWasm, type ReentryPitch } from '../poentaroWasm'

// v2: the shift counts semitones on the Jankó layout, not scale steps.
const storageKey = 'poentaro:pitch-keyboard:v2'

function loadShift() {
  try {
    const stored = Number(localStorage.getItem(storageKey))
    if (Number.isInteger(stored)) return stored
  } catch {
    // Use the default if storage is unavailable.
  }
  return 0
}

export function usePitchKeyboard() {
  const [requestedShift, setRequestedShift] = useState(loadShift)
  const keyboard = useMemo(
    () => poentaroWasm().pitchKeys(requestedShift),
    [requestedShift],
  )
  const keys: Record<string, ReentryPitch> = useMemo(
    () =>
      Object.fromEntries(
        keyboard.rows.flatMap((row) =>
          row.keys.map(({ key, pitch }) => [key, pitch]),
        ),
      ),
    [keyboard],
  )

  const shiftBy = (direction: -1 | 1) => {
    const next = poentaroWasm().pitchKeys(keyboard.shift + direction).shift
    setRequestedShift(next)
    try {
      localStorage.setItem(storageKey, String(next))
    } catch {
      // The calibration remains available in this dialog.
    }
  }

  return {
    rows: keyboard.rows,
    keys,
    shiftBy,
    canShiftDown: keyboard.canShiftDown,
    canShiftUp: keyboard.canShiftUp,
  }
}
