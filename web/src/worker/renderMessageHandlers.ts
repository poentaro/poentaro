import { poentaroWasm } from '../poentaroWasm'
import { GM_INSTRUMENTS } from '../utils/gmInstruments'
import { latestOnly } from './latestOnly'
import type { WorkerRequest, WorkerResponse } from './messages'
import { noteLabelsFor } from './noteLabels'

function handleRender(
  msg: Extract<WorkerRequest, { type: 'render' | 'prefetchRender' }>,
): void {
  const result = poentaroWasm().renderSvg(
    msg.source,
    msg.visibility,
    GM_INSTRUMENTS,
    {
      noteLabels: noteLabelsFor(msg.notation),
      pageLayout: msg.pageLayout,
      scoreOrder: msg.scoreOrder,
    },
  )
  if (result.tag === 'ok') {
    postMessage({
      type: 'ok',
      id: msg.id,
      documents: result.val.documents,
      diagnostics: result.val.diagnostics,
      diagnosticViewZones: result.val.diagnosticViewZones,
    } satisfies WorkerResponse)
    return
  }

  postMessage({
    type: 'err',
    id: msg.id,
    diagnostics: result.val.diagnostics,
    diagnosticViewZones: result.val.diagnosticViewZones,
  } satisfies WorkerResponse)
}

function handleRenderWithHighlightRange(
  msg: Extract<WorkerRequest, { type: 'renderWithHighlightRange' }>,
): void {
  const result = poentaroWasm().renderSvgWithHighlightRange(
    msg.source,
    msg.ranges,
    msg.sequenceEntries,
    msg.visibility,
    GM_INSTRUMENTS,
    {
      noteLabels: noteLabelsFor(msg.notation),
      pageLayout: msg.pageLayout,
      scoreOrder: msg.scoreOrder,
    },
  )
  if (result.tag === 'ok') {
    postMessage({
      type: 'highlightRangeOk',
      id: msg.id,
      documents: result.val.documents,
    } satisfies WorkerResponse)
    return
  }
  postMessage({
    type: 'highlightRangeErr',
    id: msg.id,
    diagnostics: result.val.diagnostics,
  } satisfies WorkerResponse)
}

/** Each keystroke asks for a render of the whole score and each caret move
 * for a highlighted one. Rendering only the newest of each keeps a burst of
 * typing from queueing a full render per key. */
export const renderLatest = latestOnly(handleRender)
/** Renders ahead are answered like any render, but queue apart from them,
 * so a newer render never drops one and one never drops a render. */
export const prefetchRenderLatest = latestOnly(handleRender)
export const renderWithHighlightRangeLatest = latestOnly(
  handleRenderWithHighlightRange,
)
