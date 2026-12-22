import type { ExportExcerpt, ScoreOrder } from '../poentaroWasm'
import type { ResolvedPartVisibility } from '../types'
import type { Notation } from './messages'

/** Exports only the selected measures, as one file. */
export interface SelectionExportRequest {
  type: 'exportSelection'
  id: number
  format: SelectionExportFormat
  source: string
  excerpt: ExportExcerpt
  visibility: ResolvedPartVisibility
  notation: Notation
  scoreOrder: ScoreOrder
}

export type SelectionExportFormat = 'pdf' | 'midi' | 'wav' | 'mp3'
