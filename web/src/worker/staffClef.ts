import type { StaffClef } from '../poentaroWasm'
import type { Notation } from './messages'

const STAFF_CLEFS: Record<Notation, StaffClef | undefined> = {
  numbered: undefined,
  violin: 'violin',
  cello: 'cello',
  abc: undefined,
  guitar: undefined,
  harmonica: undefined,
  'bass-tab': 'bass-tab',
}

/** The instrument a staff view is engraved for (which clef every staff
 * gets, or tab for a bass), or `undefined` for the views drawn by the numbered layout. */
export function staffClefFor(notation: Notation): StaffClef | undefined {
  return STAFF_CLEFS[notation]
}
