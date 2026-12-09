import type { RefObject } from 'react'
import { useCallback, useEffect, useMemo, useState } from 'react'
import type {
  EditorHandle,
  MeasureSpan,
  SequenceEntry,
  SequenceEntryRange,
  SequenceSelection,
} from '../types'

export interface SelectedSequenceRange {
  start: number
  end: number
  entryRanges: SequenceEntryRange[]
  /** The written measures the selected entries cover, first to last in the
   * score: the measure range the selection puts in the editor. */
  coveredMeasures: { start: number; end: number }
}

interface LineRange {
  startLine: number
  endLine: number
}

/**
 * Resolves a single `sequence` entry (by its 0-based index into
 * `sequenceEntries`) to its own source line range. A repeated label (e.g.
 * the closing `Intro` in `Intro, A, B, C, Intro`) resolves to the same
 * written measures — and therefore the same lines — as every other
 * occurrence, since `sequence` only replays already-written measures
 * rather than duplicating them in the source.
 */
function resolveEntryLineRange(
  sequenceEntries: SequenceEntry[],
  measureSpans: MeasureSpan[],
  index: number,
): LineRange | null {
  const entry = sequenceEntries[index]
  const startSpan = measureSpans[entry?.startMeasureIndex ?? -1]
  const endSpan = measureSpans[entry?.endMeasureIndex ?? -1]
  if (!startSpan || !endSpan) return null
  return { startLine: startSpan.startLine, endLine: endSpan.endLine }
}

/**
 * Resolves a chain-order range of `sequence` entries (indices into
 * `sequenceEntries`, already sorted so `startIndex <= endIndex`) to one
 * source line range per entry.
 *
 * A chain can reference sections out of document order (e.g. `c, a` when
 * the file declares sections `a, b, c`), so the entries aren't necessarily
 * contiguous, or even ascending, in the source. Returning one range per
 * entry — rather than collapsing the whole selection into a single
 * min/max span — lets the caller build a genuinely disjoint Monaco
 * selection that covers exactly the selected entries and nothing that
 * merely sits between them in the document (e.g. "b", when the chain is
 * "c, a"). See the regression test for the concrete case.
 *
 * An entry with no resolvable measure span (out of bounds, or referencing a
 * measure index `measureSpans` doesn't have) is skipped rather than failing
 * the whole selection.
 */
export function computeSequenceSelectionLineRanges(
  sequenceEntries: SequenceEntry[],
  measureSpans: MeasureSpan[],
  startIndex: number,
  endIndex: number,
): LineRange[] {
  const ranges: LineRange[] = []
  for (let i = startIndex; i <= endIndex; i++) {
    const range = resolveEntryLineRange(sequenceEntries, measureSpans, i)
    if (range) ranges.push(range)
  }
  return ranges
}

/**
 * Resolves a chain-order range of `sequence` entries to one measure-index
 * range per entry — the disjoint-measure-range analogue of
 * `computeSequenceSelectionLineRanges`, but simpler: a sequence entry
 * already carries its own `start_measure_index`/`end_measure_index`
 * directly, with no `measureSpans` round-trip needed. Feeds the SVG
 * preview's highlight (`notifySelection`'s `measureRanges` argument), which
 * — like the Monaco selection — must highlight exactly the selected entries
 * and nothing merely sitting between them in the document (e.g. "B" when
 * the chain is "C, A").
 */
export function computeSequenceSelectionMeasureRanges(
  sequenceEntries: SequenceEntry[],
  startIndex: number,
  endIndex: number,
): { start: number; end: number }[] {
  const ranges: { start: number; end: number }[] = []
  for (let i = startIndex; i <= endIndex; i++) {
    const entry = sequenceEntries[i]
    if (entry) {
      ranges.push({
        start: entry.startMeasureIndex,
        end: entry.endMeasureIndex,
      })
    }
  }
  return ranges
}

/**
 * The smallest single line range spanning every given range — used where a
 * single contiguous range is unavoidable (the `selectedMeasureRange`
 * envelope that drives the selection badge, "play selection", the
 * keyboard-shortcut gate, and the preview's scroll-to-selection target),
 * as opposed to `computeSequenceSelectionLineRanges`'s disjoint per-entry
 * ranges, which drive the actual Monaco selection.
 */
export function envelopeOfLineRanges(ranges: LineRange[]): LineRange | null {
  if (ranges.length === 0) return null
  return {
    startLine: Math.min(...ranges.map((r) => r.startLine)),
    endLine: Math.max(...ranges.map((r) => r.endLine)),
  }
}

function envelopeOfMeasureRanges(ranges: { start: number; end: number }[]): {
  start: number
  end: number
} {
  return {
    start: Math.min(...ranges.map((r) => r.start)),
    end: Math.max(...ranges.map((r) => r.end)),
  }
}

function selectionEntryRanges(indices: number[]): SequenceEntryRange[] {
  const ranges: SequenceEntryRange[] = []
  for (const index of indices) {
    const last = ranges.at(-1)
    if (last && index === last.end + 1) {
      last.end = index
    } else {
      ranges.push({ start: index, end: index })
    }
  }
  return ranges
}

function indicesInRange(first: number, last: number) {
  const start = Math.min(first, last)
  return Array.from(
    { length: Math.abs(first - last) + 1 },
    (_, offset) => start + offset,
  )
}

export function useSequenceNavigation(
  sequenceEntries: SequenceEntry[],
  measureSpans: MeasureSpan[],
  editorRef: RefObject<EditorHandle | null>,
  notifySelection: (
    firstLine: number,
    lastLine: number,
    isEmpty: boolean,
    revealLine?: number,
    measureRanges?: { start: number; end: number }[],
    immediate?: boolean,
    sequenceSelection?: SequenceSelection,
  ) => void,
  /**
   * Owned by the caller (`useAppController`) rather than this hook, and
   * also handed to `useMeasureAudioPlayback` (inside `usePoentaroWorker`,
   * constructed before this hook runs since this hook needs
   * `usePoentaroWorker`'s own `notifySelection` output) — a ref lets that
   * earlier-constructed consumer read the latest selection at click time
   * without a circular dependency between the two hooks.
   */
  selectedSequenceRangeRef: RefObject<SelectedSequenceRange | null>,
  /** Mirrors `useSectionNavigation`'s param of the same name — see its doc
   * comment. */
  clearNoMountedEditorHighlights: () => void,
) {
  const [dragStartIndex, setDragStartIndex] = useState<number | null>(null)
  const [dragCurrentIndex, setDragCurrentIndex] = useState<number | null>(null)
  const [selectedIndices, setSelectedIndices] = useState<number[]>([])
  const activeHighlightedIndices = useMemo(() => {
    if (dragStartIndex === null || dragCurrentIndex === null) {
      return new Set(selectedIndices)
    }
    return new Set(indicesInRange(dragStartIndex, dragCurrentIndex))
  }, [dragStartIndex, dragCurrentIndex, selectedIndices])

  const selectedSequenceRange = useMemo(() => {
    const [entryStartIndex] = selectedIndices
    const entryEndIndex = selectedIndices.at(-1)
    if (entryStartIndex === undefined || entryEndIndex === undefined)
      return null
    const startEntry = sequenceEntries[entryStartIndex]
    const endEntry = sequenceEntries[entryEndIndex]
    if (!startEntry || !endEntry) return null
    return {
      start: startEntry.startMeasureIndex,
      end: endEntry.endMeasureIndex,
      entryRanges: selectionEntryRanges(selectedIndices),
      coveredMeasures: envelopeOfMeasureRanges(
        selectedIndices.flatMap((index) =>
          computeSequenceSelectionMeasureRanges(sequenceEntries, index, index),
        ),
      ),
    }
  }, [selectedIndices, sequenceEntries])

  const selectEntries = useCallback(
    (indices: number[], revealIndex: number, focusEditor: boolean) => {
      setSelectedIndices(indices)
      if (!editorRef.current) clearNoMountedEditorHighlights()

      const lineRanges = indices.flatMap((index) =>
        computeSequenceSelectionLineRanges(
          sequenceEntries,
          measureSpans,
          index,
          index,
        ),
      )
      const envelope = envelopeOfLineRanges(lineRanges)
      if (!envelope) {
        const editor = editorRef.current?.getEditor()
        const position = editor?.getPosition()
        if (position) editor?.setPosition(position)
        notifySelection(0, 0, true, undefined, undefined, true)
        return
      }

      const measureRanges = indices.flatMap((index) =>
        computeSequenceSelectionMeasureRanges(sequenceEntries, index, index),
      )
      const revealLine =
        resolveEntryLineRange(sequenceEntries, measureSpans, revealIndex)
          ?.startLine ?? envelope.startLine
      editorRef.current?.setSelectionsByLines(
        lineRanges,
        revealLine,
        focusEditor,
      )
      notifySelection(
        envelope.startLine,
        envelope.endLine,
        false,
        revealLine,
        measureRanges,
        true,
        {
          entryRanges: selectionEntryRanges(indices),
          revealEntryIndex: revealIndex,
        },
      )
    },
    [
      sequenceEntries,
      measureSpans,
      editorRef,
      notifySelection,
      clearNoMountedEditorHighlights,
    ],
  )

  const handleSequenceEntryRangeSelect = (start: number, end: number) =>
    selectEntries(indicesInRange(start, end), end, true)

  const handleSequenceEntryClick = (index: number) =>
    selectEntries([index], index, true)

  const handleSequenceEntryToggle = (index: number, checked: boolean) => {
    const indices = checked
      ? [...selectedIndices, index].sort((a, b) => a - b)
      : selectedIndices.filter((entry) => entry !== index)
    selectEntries(indices, checked ? index : (indices[0] ?? index), false)
  }

  useEffect(() => {
    const clearDrag = () => {
      setDragStartIndex(null)
      setDragCurrentIndex(null)
    }
    window.addEventListener('mouseup', clearDrag)
    return () => window.removeEventListener('mouseup', clearDrag)
  }, [])

  // Kept in sync every render (not via effect) so `useMeasureAudioPlayback`
  // can read the latest selection at click time through the stable ref —
  // see the parameter doc comment above for why the ref is owned by the
  // caller instead of this hook.
  selectedSequenceRangeRef.current = selectedSequenceRange

  return {
    selectedSequenceRange,
    sequenceJumpToolbarProps: {
      entries: sequenceEntries.map(({ label }, key) => ({ key, label })),
      dragStart: dragStartIndex,
      setDragStart: setDragStartIndex,
      setDragCurrent: setDragCurrentIndex,
      highlighted: activeHighlightedIndices,
      onJump: handleSequenceEntryClick,
      onRange: handleSequenceEntryRangeSelect,
      onToggle: handleSequenceEntryToggle,
    },
  }
}
