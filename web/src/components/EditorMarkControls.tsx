import { ChevronDown, Music } from 'lucide-react'
import * as R from 'remeda'
import type { NotationMark } from '../poentaroWasm'
import type { EditorSelection, RangeEditOperation } from '../types'
import { EditorToolbarButton } from './EditorToolbarButton'
import { ResponsiveMenu } from './ResponsiveMenu'
import { SlurIcon } from './SlurIcon'
import { TieIcon } from './TieIcon'

const notationMarks = {
  fermata: 'Add fermata',
  breath: 'Add breath mark',
  accent: 'Add accent',
  ritardando: 'Add ritardando (rit.)',
  accelerando: 'Add accelerando (accel.)',
} satisfies Record<NotationMark, string>

interface EditorMarkControlsProps {
  ranges: EditorSelection[] | null
  readOnly: boolean
  onEditSelection: (
    ranges: EditorSelection[],
    operation: RangeEditOperation,
  ) => void
}

export function EditorMarkControls({
  ranges,
  readOnly,
  onEditSelection,
}: EditorMarkControlsProps) {
  return (
    <>
      <EditorToolbarButton
        label="Slur/Unslur"
        icon={<SlurIcon size={14} />}
        disabled={ranges === null}
        onClick={() => {
          if (ranges === null) return
          onEditSelection(ranges, {
            kind: 'toggleSlur',
          })
        }}
      />
      <EditorToolbarButton
        label="Tie/Untie"
        icon={<TieIcon size={14} />}
        disabled={ranges === null}
        onClick={() => {
          if (ranges === null) return
          onEditSelection(ranges, {
            kind: 'toggleTie',
          })
        }}
      />
      <ResponsiveMenu.Root>
        <ResponsiveMenu.Trigger asChild>
          <button
            type="button"
            className="preview-export-btn"
            disabled={readOnly || ranges === null}
          >
            <Music size={14} aria-hidden="true" />
            Marks
            <ChevronDown size={12} aria-hidden="true" />
          </button>
        </ResponsiveMenu.Trigger>
        <ResponsiveMenu.Content
          className="export-menu-list"
          align="start"
          sideOffset={4}
          title="Marks"
        >
          {R.entries(notationMarks).map(([mark, label]) => (
            <ResponsiveMenu.Item
              key={mark}
              className="export-menu-item"
              onSelect={() => {
                if (ranges === null) return
                onEditSelection(ranges, {
                  kind: 'addNotationMark',
                  mark,
                })
              }}
            >
              {label}
            </ResponsiveMenu.Item>
          ))}
        </ResponsiveMenu.Content>
      </ResponsiveMenu.Root>
    </>
  )
}
