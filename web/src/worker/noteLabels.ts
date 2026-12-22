import type { NoteLabels } from '../poentaroWasm'
import type { Notation } from './messages'

const NOTE_LABELS: Record<Notation, NoteLabels> = {
  numbered: 'degrees',
  violin: 'degrees',
  cello: 'degrees',
  abc: 'letter-names',
  guitar: 'guitar-chords',
  harmonica: 'harmonica-tabs',
  'bass-tab': 'bass-tab',
}

/** What the numbered layout's note heads read as for the preview's notation:
 * the ABC view swaps each degree for its letter name, the guitar view
 * follows each degree with its letter name (`1 (C)`) and draws a chord
 * diagram at each chord symbol, the harmonica view swaps each degree for its
 * harmonica tab, and the bass tab view for its fret, at its string's height. */
export function noteLabelsFor(notation: Notation): NoteLabels {
  return NOTE_LABELS[notation]
}
