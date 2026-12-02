import type { PitchDegree } from '../poentaroWasm'
import { pitchKeys } from '../utils/scorePitchInput'

const scaleDegrees: Record<PitchDegree, string> = {
  one: '1',
  two: '2',
  three: '3',
  four: '4',
  five: '5',
  six: '6',
  seven: '7',
}

export function PitchKeyboardLegend() {
  return (
    <ul className="score-input-keyboard">
      {Object.entries(pitchKeys).map(([key, { degree, octave }]) => (
        <li key={key}>
          <kbd>{key.toUpperCase()}</kbd>
          <span>
            {scaleDegrees[degree]}
            {octave < 0 ? ',' : octave > 0 ? '′' : ''}
          </span>
        </li>
      ))}
    </ul>
  )
}
