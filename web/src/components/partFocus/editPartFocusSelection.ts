import type { RefObject } from 'react'
import { poentaroWasm } from '../../poentaroWasm'
import type { EditorSelection, RangeEditOperation } from '../../types'
import { byteOffsetToStringIndex } from '../../utils/byteSpan'
import { editSourceRange } from '../../utils/editSourceRange'
import type { MountedEditor } from './usePartFocusSelection'

export function applyPartFocusSelectionEdit(
  mounted: MountedEditor,
  editingSelectionRef: RefObject<boolean>,
  source: string,
  abbreviation: string,
  stream: string,
  draft: string,
  ranges: EditorSelection[],
  operation: RangeEditOperation,
) {
  const { ed } = mounted
  const model = ed.getModel()
  if (!model || model.getValue() !== stream) return
  const edited = editPartFocusSelection(
    source,
    abbreviation,
    stream,
    draft,
    ranges,
    operation,
  )
  if (!edited) return
  editingSelectionRef.current = true
  ed.pushUndoStop()
  const applied = ed.executeEdits(
    'part-focus-toolbar',
    [{ range: model.getFullModelRange(), text: edited.stream }],
    () =>
      edited.ranges.map(({ start, end }) => {
        const positionAt = (offset: number) =>
          model.getPositionAt(byteOffsetToStringIndex(edited.stream, offset))
        return mounted.monacoApi.Selection.fromPositions(
          positionAt(start),
          positionAt(end),
        )
      }),
  )
  if (!applied) editingSelectionRef.current = false
  ed.pushUndoStop()
  ed.focus()
}

function editPartFocusSelection(
  source: string,
  abbreviation: string,
  stream: string,
  draft: string,
  ranges: EditorSelection[],
  operation: RangeEditOperation,
) {
  const wasm = poentaroWasm()
  const draftRanges = wasm.partStreamRangesToSource(
    source,
    abbreviation,
    stream,
    ranges,
  )
  // Run the score's normal notation edit with the part's mapped selection,
  // then bring the edited notes and selection back into the stream.
  const edited = editSourceRange(draft, draftRanges, operation)
  if (edited.source === draft) return
  const extracted = wasm.extractPartStream(edited.source, abbreviation)
  if (extracted.tag !== 'ok' || extracted.val.text === stream) return
  const nextStream = extracted.val.text
  if (
    wasm.applyPartStream(source, abbreviation, nextStream).source === undefined
  )
    return
  return {
    stream: nextStream,
    ranges: wasm.sourceRangesToPartStream(
      edited.source,
      abbreviation,
      nextStream,
      edited.ranges,
    ),
  }
}
