import { ListMusic } from 'lucide-react'
import { useState } from 'react'
import { poentaroWasm, type StreamablePart } from '../../poentaroWasm'
import { ensureWasmInit } from '../../wasmInit'
import { ResponsiveMenu } from '../ResponsiveMenu'
import { TooltipButton } from '../ToolbarTooltip'
import './PartFocusEditor.css'

const LABEL = 'Edit part as stream'

export interface FocusedPart {
  part: StreamablePart
  draft:
    | { kind: 'written'; lines: string[] }
    | { kind: 'stream'; text: string; initialCursorOffset: number | undefined }
}

interface PartFocusMenuProps {
  source: string
  measureIndex: number | undefined
  onChoose: (part: FocusedPart) => void
}

/** The editor toolbar's part picker for the part focus editor: every
 * declared part, in declaration order. When re-barring is unavailable,
 * the editor opens the part’s written lines. */
export function PartFocusMenu({
  source,
  measureIndex,
  onChoose,
}: PartFocusMenuProps) {
  const [parts, setParts] = useState<StreamablePart[] | null>(null)

  const loadParts = (open: boolean) => {
    if (!open) return
    void ensureWasmInit().then(() =>
      setParts(poentaroWasm().listStreamableParts(source)),
    )
  }

  const choose = (part: StreamablePart) => {
    const response = poentaroWasm().extractPartStream(source, part.abbreviation)
    if (response.tag === 'err') return
    onChoose({
      part,
      draft:
        response.tag === 'written-lines'
          ? { kind: 'written', lines: response.val }
          : {
              kind: 'stream',
              text: response.val.text,
              initialCursorOffset:
                measureIndex === undefined
                  ? undefined
                  : response.val.measureStarts[measureIndex],
            },
    })
  }

  return (
    <ResponsiveMenu.Root onOpenChange={loadParts}>
      <ResponsiveMenu.Trigger asChild>
        <TooltipButton
          type="button"
          className="editor-toolbar-button"
          aria-label={LABEL}
          tooltip={LABEL}
        >
          <ListMusic size={14} aria-hidden="true" />
        </TooltipButton>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content
        className="export-menu-list"
        align="start"
        sideOffset={4}
        title={LABEL}
      >
        {parts?.length === 0 && (
          <ResponsiveMenu.Label className="export-menu-section-title">
            No parts declared
          </ResponsiveMenu.Label>
        )}
        {parts?.map((part) => (
          <ResponsiveMenu.Item
            key={part.abbreviation}
            className="export-menu-item part-focus-menu-item"
            onSelect={() => choose(part)}
            data-testid="part-focus-part-item"
            data-abbreviation={part.abbreviation}
          >
            <span className="part-focus-menu-name">
              {part.displayName} [{part.abbreviation}]
            </span>
            <span className="part-focus-menu-kind">{part.kind}</span>
            {part.ineligibleReason !== undefined && (
              <span className="part-focus-menu-reason">
                {part.ineligibleReason}
              </span>
            )}
          </ResponsiveMenu.Item>
        ))}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
