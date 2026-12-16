import type { ComponentProps } from 'react'
import { PartFocusEditor } from './PartFocusEditor'
import type { FocusedPart } from './PartFocusMenu'
import { WrittenPartEditor } from './WrittenPartEditor'

type FocusedPartEditorProps = Omit<
  ComponentProps<typeof PartFocusEditor>,
  'part' | 'initialStream' | 'initialCursorOffset'
> & { focusedPart: FocusedPart }

export function FocusedPartEditor({
  focusedPart: { part, draft },
  ...props
}: FocusedPartEditorProps) {
  if (draft.kind === 'written') {
    return (
      <WrittenPartEditor
        part={part}
        readOnly={props.readOnly}
        source={props.source}
        initialLines={draft.lines}
        onApply={props.onApply}
        onCancel={props.onCancel}
        onDraftChange={props.onDraftChange}
      />
    )
  }
  return (
    <PartFocusEditor
      {...props}
      part={part}
      initialStream={draft.text}
      initialCursorOffset={draft.initialCursorOffset}
    />
  )
}
