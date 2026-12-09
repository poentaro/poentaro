import { CheckIcon, ChevronDownIcon, Pencil1Icon } from '@radix-ui/react-icons'
import { ListOrdered } from 'lucide-react'
import type { ReactNode } from 'react'
import * as R from 'remeda'
import type { PreviewLayout } from '../hooks/usePreviewLayout'
import type { ScoreOrder } from '../poentaroWasm'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'

const ORDERS = {
  written: { label: 'Written', icon: <Pencil1Icon /> },
  expanded: { label: 'Expanded', icon: <ListOrdered /> },
} satisfies Record<ScoreOrder, { label: string; icon: ReactNode }>

function ScoreOrderLabel({ label, icon }: (typeof ORDERS)[ScoreOrder]) {
  return (
    <>
      <span className="notation-toggle-icon" aria-hidden="true">
        {icon}
      </span>
      <span className="preview-toolbar-label">{label}</span>
    </>
  )
}

export function ScoreOrderToggle({
  layout,
}: {
  layout: Pick<PreviewLayout, 'scoreOrder' | 'setScoreOrder'>
}) {
  const { scoreOrder } = layout
  const triggerLabel = `Score order: ${ORDERS[scoreOrder].label}`
  return (
    <ResponsiveMenu.Root>
      <ResponsiveMenu.Trigger asChild>
        <TooltipButton
          type="button"
          className="preview-export-btn notation-toggle-trigger"
          aria-label={triggerLabel}
          tooltip={triggerLabel}
        >
          <ScoreOrderLabel {...ORDERS[scoreOrder]} />
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </TooltipButton>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content
        className="export-menu-list"
        align="end"
        sideOffset={4}
        title="Score order"
      >
        <ScoreOrderItems layout={layout} />
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}

export function ScoreOrderItems({
  layout: { scoreOrder, setScoreOrder },
}: {
  layout: Pick<PreviewLayout, 'scoreOrder' | 'setScoreOrder'>
}) {
  return (
    <>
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
    </>
  )
}
