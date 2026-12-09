import { CheckIcon, ChevronDownIcon } from '@radix-ui/react-icons'
import { ListOrdered } from 'lucide-react'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'

interface NavigationProps<Key extends string | number> {
  kind: 'Sections' | 'Sequence'
  entries: { key: Key; label: string }[]
  highlighted: ReadonlySet<Key>
  onJump: (key: Key) => void
}

/** The section or sequence picker: one dropdown at every width, showing the
 * selected entry and its position, e.g. "Chorus 2/3". */
export function ScoreNavigation<Key extends string | number>({
  kind,
  entries,
  highlighted,
  onJump,
}: NavigationProps<Key>) {
  if (entries.length === 0) return null

  const selectedIndex = entries.findIndex((entry) => highlighted.has(entry.key))
  const selected = entries[selectedIndex]
  const label = selected?.label ?? kind
  const triggerLabel = selected ? `${kind}: ${label}` : kind
  return (
    <ResponsiveMenu.Root>
      <ResponsiveMenu.Trigger asChild>
        <TooltipButton
          type="button"
          className="preview-export-btn score-navigation-trigger"
          aria-label={triggerLabel}
          tooltip={triggerLabel}
        >
          <ListOrdered size={16} aria-hidden="true" />
          <span className="preview-toolbar-label">{label}</span>
          {selected && (
            <span className="preview-toolbar-label score-navigation-position">
              {selectedIndex + 1}/{entries.length}
            </span>
          )}
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </TooltipButton>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content className="export-menu-list" title={kind}>
        {entries.map(({ key, label }) => (
          <ResponsiveMenu.Item
            key={key}
            className="export-menu-item notation-toggle-item"
            onSelect={() => onJump(key)}
          >
            {label}
            {highlighted.has(key) && <CheckIcon aria-label="selected" />}
          </ResponsiveMenu.Item>
        ))}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
