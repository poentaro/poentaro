import type { ReactNode } from 'react'
import * as R from 'remeda'
import type { NotationMark } from '../poentaroWasm'
import type { EditorSelection, RangeEditOperation } from '../types'
import { EditorToolbarButton } from './EditorToolbarButton'
import { SlurIcon } from './SlurIcon'
import { TieIcon } from './TieIcon'

const notationMarks = {
  fermata: {
    label: 'Add fermata',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="M1.5 9a5.5 5.5 0 0 1 11 0"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
        <circle cx="7" cy="8.5" r="1.4" fill="currentColor" />
      </svg>
    ),
  },
  breath: {
    label: 'Add breath mark',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="M5 5.5a2 2 0 1 1 4 0c0 2.5-2 4.2-4.4 5 .9-.9 1.5-1.9 1.6-3.2A2 2 0 0 1 5 5.5Z"
          fill="currentColor"
        />
      </svg>
    ),
  },
  accent: {
    label: 'Add accent',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="m2 4 10 3-10 3"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
      </svg>
    ),
  },
  crescendo: {
    label: 'Add crescendo',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="m2 7 10-3M2 7l10 3"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
      </svg>
    ),
  },
  diminuendo: {
    label: 'Add diminuendo',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="m2 4 10 3M2 10l10-3"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
      </svg>
    ),
  },
  ritardando: {
    label: 'Add ritardando (rit.)',
    icon: <span aria-hidden="true">rit.</span>,
  },
  accelerando: {
    label: 'Add accelerando (accel.)',
    icon: <span aria-hidden="true">accel.</span>,
  },
} satisfies Record<NotationMark, { label: string; icon: ReactNode }>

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
      {R.entries(notationMarks).map(([mark, { label, icon }]) => (
        <EditorToolbarButton
          key={mark}
          label={label}
          icon={icon}
          disabled={readOnly || ranges === null}
          onClick={() => {
            if (ranges === null) return
            onEditSelection(ranges, { kind: 'addNotationMark', mark })
          }}
        />
      ))}
    </>
  )
}
