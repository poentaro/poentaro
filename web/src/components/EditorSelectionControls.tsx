import { ChevronDown, ChevronUp } from 'lucide-react'
import type { ReactNode } from 'react'
import * as R from 'remeda'
import type { NotationMark } from '../poentaroWasm'
import type { EditorSelection, RangeEditOperation } from '../types'
import { EditorToolbarButton } from './EditorToolbarButton'
import { SlurIcon } from './SlurIcon'
import { TieIcon } from './TieIcon'

const notationMarks = {
  fermata: {
    label: 'Toggle fermata',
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
    label: 'Toggle breath mark',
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
    label: 'Toggle accent',
    icon: (
      <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
        <path
          d="m4 1.5 6 2-6 2M9 7v4"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
        <ellipse cx="7" cy="11.5" rx="2.7" ry="1.7" fill="currentColor" />
      </svg>
    ),
  },
  crescendo: {
    label: 'Toggle crescendo',
    icon: (
      <svg width="20" height="14" viewBox="0 0 20 14" aria-hidden="true">
        <path
          d="M18 4.5 2 7l16 2.5"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
      </svg>
    ),
  },
  diminuendo: {
    label: 'Toggle diminuendo',
    icon: (
      <svg width="20" height="14" viewBox="0 0 20 14" aria-hidden="true">
        <path
          d="M2 4.5 18 7 2 9.5"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
      </svg>
    ),
  },
  ritardando: {
    label: 'Toggle ritardando (rit.)',
    icon: <span aria-hidden="true">rit.</span>,
  },
  accelerando: {
    label: 'Toggle accelerando (accel.)',
    icon: <span aria-hidden="true">accel.</span>,
  },
} satisfies Record<NotationMark, { label: string; icon: ReactNode }>

interface EditorSelectionControlsProps {
  ranges: EditorSelection[] | null
  measureRemark?: ReactNode
  readOnly: boolean
  partOnly?: boolean
  onEditSelection: (
    ranges: EditorSelection[],
    operation: RangeEditOperation,
  ) => void
}

export function EditorSelectionControls({
  ranges,
  measureRemark,
  readOnly,
  partOnly = false,
  onEditSelection,
}: EditorSelectionControlsProps) {
  const disabled = readOnly || ranges === null
  const edit = (operation: RangeEditOperation) => {
    if (disabled || ranges === null) return
    onEditSelection(ranges, operation)
  }
  return (
    <>
      <EditorToolbarButton
        label="Octave up"
        icon={<ChevronUp size={14} aria-hidden="true" />}
        disabled={disabled}
        onClick={() => edit({ kind: 'shiftOctave', delta: 1 })}
      />
      <EditorToolbarButton
        label="Octave down"
        icon={<ChevronDown size={14} aria-hidden="true" />}
        disabled={disabled}
        onClick={() => edit({ kind: 'shiftOctave', delta: -1 })}
      />
      <EditorToolbarButton
        label="Slur/Unslur"
        icon={<SlurIcon size={14} />}
        disabled={disabled}
        onClick={() => edit({ kind: 'toggleSlur' })}
      />
      <EditorToolbarButton
        label="Tie/Untie"
        icon={<TieIcon size={14} />}
        disabled={disabled}
        onClick={() => edit({ kind: 'toggleTie' })}
      />
      {measureRemark}
      {R.entries(notationMarks)
        .filter(
          ([mark]) =>
            !partOnly || (mark !== 'ritardando' && mark !== 'accelerando'),
        )
        .map(([mark, { label, icon }]) => (
          <EditorToolbarButton
            key={mark}
            label={label}
            icon={icon}
            disabled={disabled}
            onClick={() => edit({ kind: 'toggleNotationMark', mark })}
          />
        ))}
    </>
  )
}
