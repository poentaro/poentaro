import { useEffect, useMemo, useRef, useState } from 'react'
import { poentaroWasm, type StreamablePart } from '../../poentaroWasm'
import { PartFocusHeader } from './PartFocusHeader'
import './PartFocusEditor.css'

interface WrittenPartEditorProps {
  part: StreamablePart
  readOnly: boolean
  source: string
  initialLines: string[]
  onApply: (source: string) => void
  onCancel: () => void
  onDraftChange: (source: string | null) => void
}

export function WrittenPartEditor({
  part,
  readOnly,
  source,
  initialLines,
  onApply,
  onCancel,
  onDraftChange,
}: WrittenPartEditorProps) {
  const [initialSource] = useState(source)
  const [lines, setLines] = useState(initialLines)
  const firstLine = useRef<HTMLTextAreaElement>(null)
  const sourceChanged = source !== initialSource
  const result = useMemo(
    () =>
      poentaroWasm().applyWrittenPartLines(
        initialSource,
        part.abbreviation,
        lines,
      ),
    [initialSource, part.abbreviation, lines],
  )
  const draft = sourceChanged ? undefined : result.source

  useEffect(() => {
    firstLine.current?.focus()
  }, [])
  useEffect(() => {
    onDraftChange(draft ?? null)
  }, [draft, onDraftChange])
  useEffect(() => () => onDraftChange(null), [onDraftChange])
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !event.defaultPrevented) onCancel()
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [onCancel])

  const canApply =
    !readOnly && draft !== undefined && result.changedMeasureCount > 0

  return (
    <div className="editor part-focus-editor" data-testid="part-focus-editor">
      <PartFocusHeader
        part={part}
        status={
          sourceChanged
            ? 'Score changed. Reopen this part to apply edits.'
            : undefined
        }
        changedMeasureCount={result.changedMeasureCount}
        errorCount={0}
        onCancel={onCancel}
        onApply={canApply ? () => onApply(draft) : undefined}
      />
      <ol className="part-focus-written-lines">
        {lines.map((line, index) => (
          // Each field keeps its position for the lifetime of the editor.
          // biome-ignore lint/suspicious/noArrayIndexKey: Written lines cannot be reordered.
          <li key={index}>
            <textarea
              aria-label={`Written line ${index + 1}`}
              readOnly={readOnly}
              ref={index === 0 ? firstLine : undefined}
              rows={1}
              value={line}
              onChange={(event) => {
                const value = event.currentTarget.value
                setLines((previous) => previous.with(index, value))
              }}
            />
          </li>
        ))}
      </ol>
    </div>
  )
}
