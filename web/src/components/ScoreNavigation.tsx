import { CheckIcon, ChevronDownIcon } from '@radix-ui/react-icons'
import { ListOrdered } from 'lucide-react'
import { CheckboxPickerRow } from './CheckboxPickerRow'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'

interface NavigationProps<Key extends string | number> {
  kind: 'Sections' | 'Sequence'
  entries: { key: Key; label: string }[]
  highlighted: ReadonlySet<Key>
  onJump: (key: Key) => void
  onToggle?: (key: Key, checked: boolean) => void
}

/** The section or sequence picker: one dropdown at every width. With
 * `onToggle`, each row also has a checkbox, so several entries can be
 * picked; otherwise the trigger shows the selected entry and its position,
 * e.g. "Chorus 2/3". */
export function ScoreNavigation<Key extends string | number>({
  kind,
  entries,
  highlighted,
  onJump,
  onToggle,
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
          className={
            onToggle
              ? 'preview-export-btn score-navigation-trigger score-navigation-trigger--picker'
              : 'preview-export-btn score-navigation-trigger'
          }
          aria-label={triggerLabel}
          tooltip={triggerLabel}
        >
          <ListOrdered size={16} aria-hidden="true" />
          <span className="preview-toolbar-label">
            {onToggle ? kind : label}
          </span>
          {selected && !onToggle && (
            <span className="preview-toolbar-label score-navigation-position">
              {selectedIndex + 1}/{entries.length}
            </span>
          )}
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </TooltipButton>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content className="export-menu-list" title={kind}>
        {entries.map(({ key, label }) =>
          onToggle ? (
            <CheckboxPickerRow
              key={key}
              label={label}
              checked={highlighted.has(key)}
              onSelect={() => onJump(key)}
              onCheckedChange={(checked) => onToggle(key, checked)}
            />
          ) : (
            <ResponsiveMenu.Item
              key={key}
              className="export-menu-item notation-toggle-item"
              onSelect={() => onJump(key)}
            >
              {label}
              {highlighted.has(key) && <CheckIcon aria-label="selected" />}
            </ResponsiveMenu.Item>
          ),
        )}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
