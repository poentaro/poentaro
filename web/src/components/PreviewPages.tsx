import { type CSSProperties, memo } from 'react'
import type { SvgDocument } from '../poentaroWasm'
import type { StaffScore } from '../worker/messages'
import { renderSvgDocument } from './PreviewSvgRenderer'

interface PreviewPagesProps {
  documents: SvgDocument[]
  /** When set, its Verovio-engraved staff-notation pages are shown instead
   * of `documents`. */
  staffScore: StaffScore | null
  /** Screen view's page on show; the rest stay in the DOM but hidden, so
   * selection and playback still find their targets. `null` shows every
   * page. */
  visiblePage: number | null
}

/** One Verovio page. Memoized on the page's SVG text: React re-sets
 * `innerHTML` whenever the `dangerouslySetInnerHTML` object is new, which
 * would wipe what's painted onto the page (the staff measure highlight) on
 * every unrelated re-render. */
const StaffPage = memo(function StaffPage({
  svg,
  hidden,
}: {
  svg: string
  hidden: boolean
}) {
  return (
    <div
      hidden={hidden}
      className="preview-page preview-page--staff"
      data-testid="staff-page"
      // biome-ignore lint/security/noDangerouslySetInnerHtml: Verovio's own SVG output, engraved from MEI that Rust escapes (`mei_export::escape`)
      dangerouslySetInnerHTML={{ __html: svg }}
    />
  )
})

export function PreviewPages({
  documents,
  staffScore,
  visiblePage,
}: PreviewPagesProps) {
  const hidden = (i: number) => visiblePage !== null && i !== visiblePage
  if (staffScore) {
    return staffScore.pages.map((page, i) => (
      // biome-ignore lint/suspicious/noArrayIndexKey: pages have no stable identifier
      <StaffPage key={i} svg={page} hidden={hidden(i)} />
    ))
  }
  return documents.map((doc, i) => (
    // biome-ignore lint/suspicious/noArrayIndexKey: pages have no stable identifier
    <NumberedPage key={i} doc={doc} index={i} hidden={hidden(i)} />
  ))
}

/** One numbered-notation page. A render returns every page anew, but most
 * edits change only a few of them: skipping the pages whose fingerprint
 * (a hash of the page's content, from Rust) is unchanged keeps React from
 * rebuilding and diffing thousands of SVG elements per keystroke. */
const NumberedPage = memo(
  function NumberedPage({
    doc,
    index,
    hidden,
  }: {
    doc: SvgDocument
    index: number
    hidden: boolean
  }) {
    return (
      <div
        className="preview-page preview-page--numbered"
        hidden={hidden}
        style={
          {
            '--page-aspect-ratio': `${Math.round(doc.widthPt)} / ${Math.round(doc.heightPt)}`,
          } as CSSProperties
        }
      >
        {renderSvgDocument(doc, index)}
      </div>
    )
  },
  (previous, next) =>
    previous.index === next.index &&
    previous.hidden === next.hidden &&
    previous.doc.fingerprint === next.doc.fingerprint,
)
