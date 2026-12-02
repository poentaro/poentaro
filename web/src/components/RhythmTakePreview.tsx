import type { SvgDocument } from '../poentaroWasm'
import { renderSvgDocument } from './PreviewSvgRenderer'

export function RhythmTakePreview({ documents }: { documents: SvgDocument[] }) {
  if (documents.length === 0) return null
  return (
    <figure className="score-input-preview" aria-label="Captured rhythm">
      {documents.map(renderSvgDocument)}
    </figure>
  )
}
