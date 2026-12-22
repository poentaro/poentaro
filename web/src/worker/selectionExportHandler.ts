import {
  type Diagnostic,
  type FontBytesByFamily,
  poentaroWasm,
} from '../poentaroWasm'
import { GM_INSTRUMENTS } from '../utils/gmInstruments'
import {
  binaryBufferFromResult,
  singleErrorDiagnostic,
} from './exportMessageHandlers'
import type { WorkerResponse } from './messages'
import { noteLabelsFor } from './noteLabels'
import type { SelectionExportRequest } from './selectionExportMessages'
import { sing } from './singer'
import { staffClefFor } from './staffClef'
import { engraveMei } from './staffMessageHandlers'

type ExportResult =
  | { tag: 'ok'; bytes: Uint8Array }
  | { tag: 'err'; diagnostics: Diagnostic[] }

const failure = (message: string): ExportResult => ({
  tag: 'err',
  diagnostics: singleErrorDiagnostic(message),
})

async function exportPdf(
  msg: SelectionExportRequest,
  fonts: FontBytesByFamily | null,
): Promise<ExportResult> {
  if (!fonts) return failure('Fonts are not yet loaded.')
  const clef = staffClefFor(msg.notation)
  if (!clef) {
    const result = poentaroWasm().generatePdf(
      msg.source,
      msg.visibility,
      fonts,
      noteLabelsFor(msg.notation),
      msg.scoreOrder,
      msg.excerpt,
    )
    return result.tag === 'ok'
      ? { tag: 'ok', bytes: result.val.pdf }
      : { tag: 'err', diagnostics: result.val.diagnostics }
  }
  const mei = poentaroWasm().renderMei(
    msg.source,
    msg.visibility,
    GM_INSTRUMENTS,
    clef,
    msg.scoreOrder,
    msg.excerpt,
  )
  if (mei.tag === 'err') return { tag: 'err', diagnostics: mei.val.diagnostics }
  const engraved = await engraveMei(mei.val.mei, { tag: 'a4' })
  if (engraved.status === 'err') return failure(engraved.message)
  const result = poentaroWasm().generateStaffPdf(
    engraved.pages,
    msg.source,
    fonts,
  )
  return result.tag === 'ok'
    ? { tag: 'ok', bytes: result.val.pdf }
    : { tag: 'err', diagnostics: result.val.diagnostics }
}

async function exportAudio(
  msg: SelectionExportRequest,
  soundfont: Uint8Array | null,
): Promise<ExportResult> {
  if (!soundfont) return failure('Soundfont is not yet loaded.')
  const { excerpt, visibility } = msg
  const vocals = await sing(
    poentaroWasm().singingPlanForMeasureRange(
      msg.source,
      excerpt.startIndex,
      excerpt.endIndex,
      false,
      excerpt.respectSequence,
      excerpt.sequenceEntries,
      visibility.soundingTracks,
      visibility.renderedTracks,
    ),
  )
  if (msg.format === 'mp3') {
    const result = poentaroWasm().generateMp3ForMeasureRange(
      msg.source,
      excerpt.startIndex,
      excerpt.endIndex,
      false,
      excerpt.respectSequence,
      excerpt.sequenceEntries,
      visibility.soundingTracks,
      undefined,
      undefined,
      undefined,
      soundfont,
      vocals,
    )
    return result.tag === 'ok'
      ? { tag: 'ok', bytes: result.val.mp3 }
      : { tag: 'err', diagnostics: result.val.diagnostics }
  }
  const result = poentaroWasm().generateWavForMeasureRange(
    msg.source,
    excerpt.startIndex,
    excerpt.endIndex,
    false,
    excerpt.respectSequence,
    excerpt.sequenceEntries,
    visibility.soundingTracks,
    { metronome: false, countIn: false },
    undefined,
    undefined,
    undefined,
    soundfont,
    vocals,
  )
  return result.tag === 'ok'
    ? { tag: 'ok', bytes: result.val.wav }
    : { tag: 'err', diagnostics: result.val.diagnostics }
}

function exportSelection(
  msg: SelectionExportRequest,
  fonts: FontBytesByFamily | null,
  soundfont: Uint8Array | null,
): Promise<ExportResult> {
  switch (msg.format) {
    case 'pdf':
      return exportPdf(msg, fonts)
    case 'midi': {
      const result = poentaroWasm().generateMidi(
        msg.source,
        msg.visibility.soundingTracks,
        msg.excerpt,
      )
      return Promise.resolve(
        result.tag === 'ok'
          ? { tag: 'ok', bytes: result.val.midi }
          : { tag: 'err', diagnostics: result.val.diagnostics },
      )
    }
    case 'wav':
    case 'mp3':
      return exportAudio(msg, soundfont)
  }
}

/** Exports only the selected measures (see `export-excerpt` in the WIT). */
export async function handleExportSelection(
  msg: SelectionExportRequest,
  fonts: FontBytesByFamily | null,
  soundfont: Uint8Array | null,
): Promise<void> {
  const result = await exportSelection(msg, fonts, soundfont).catch(
    (error: unknown) => failure(String(error)),
  )
  if (result.tag === 'err') {
    postMessage({
      type: 'selectionExportErr',
      id: msg.id,
      diagnostics: result.diagnostics,
    } satisfies WorkerResponse)
    return
  }
  const bytes = binaryBufferFromResult(result.bytes)
  postMessage(
    { type: 'selectionExport', id: msg.id, bytes } satisfies WorkerResponse,
    { transfer: [bytes] },
  )
}
