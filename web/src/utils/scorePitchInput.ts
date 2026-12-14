import type { RhythmTake } from '../poentaroWasm'

export interface RhythmInputTake
  extends Pick<RhythmTake, 'source' | 'onsets' | 'lastMeasure'> {
  part: string
}
