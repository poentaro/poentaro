import { type ByteRange, poentaroWasm } from '../poentaroWasm'
import type { EditorSelection, RangeEditOperation } from '../types'

export function toByteRanges(ranges: EditorSelection[]): ByteRange[] {
  return ranges.map(({ start, end }) => ({ startByte: start, endByte: end }))
}

export function editSourceRange(
  source: string,
  selection: EditorSelection[],
  operation: RangeEditOperation,
) {
  const wasm = poentaroWasm()
  const ranges = toByteRanges(selection)
  const result =
    operation.kind === 'shiftOctave'
      ? wasm.shiftRangeOctave(source, ranges, operation.delta)
      : operation.kind === 'toggleSlur'
        ? wasm.toggleRangeSlur(source, ranges)
        : operation.kind === 'toggleTie'
          ? wasm.toggleRangeTie(source, ranges)
          : wasm.toggleNotationMark(source, ranges, operation.mark)
  return {
    source: result.source,
    ranges: result.ranges.map(({ startByte, endByte }) => ({
      start: startByte,
      end: endByte,
    })),
  }
}
