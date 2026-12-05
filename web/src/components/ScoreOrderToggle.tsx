import {
  CheckIcon,
  ChevronDownIcon,
  FileTextIcon,
  RowsIcon,
} from '@radix-ui/react-icons'
import * as R from 'remeda'
import type { PreviewLayout } from '../hooks/usePreviewLayout'
import type { ScoreOrder } from '../poentaroWasm'
import { ResponsiveMenu } from './ResponsiveMenu'

const ORDERS = {
  written: { label: 'Written', icon: FileTextIcon },
  expanded: { label: 'Expanded', icon: RowsIcon },
} satisfies Record<ScoreOrder, { label: string; icon: typeof FileTextIcon }>

function ScoreOrderLabel({ label, icon: Icon }: (typeof ORDERS)[ScoreOrder]) {
  return (
    <>
      <span className="notation-toggle-icon" aria-hidden="true">
        <Icon />
      </span>
      {label}
    </>
  )
}

export function ScoreOrderToggle({
  layout: { scoreOrder, setScoreOrder },
}: {
  layout: Pick<PreviewLayout, 'scoreOrder' | 'setScoreOrder'>
}) {
  return (
    <ResponsiveMenu.Root>
      <ResponsiveMenu.Trigger asChild>
        <button
          type="button"
          className="preview-export-btn notation-toggle-trigger"
          aria-label={`Score order: ${ORDERS[scoreOrder].label}`}
        >
          <ScoreOrderLabel {...ORDERS[scoreOrder]} />
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </button>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content
        className="export-menu-list"
        align="end"
        sideOffset={4}
        title="Score order"
      >
        {R.entries(ORDERS).map(([value, order]) => (
          <ResponsiveMenu.Item
            key={value}
            className="export-menu-item notation-toggle-item"
            onSelect={() => setScoreOrder(value)}
          >
            <ScoreOrderLabel {...order} />
            {value === scoreOrder && (
              <CheckIcon
                className="notation-toggle-check"
                aria-label="selected"
              />
            )}
          </ResponsiveMenu.Item>
        ))}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
