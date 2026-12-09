import { CheckIcon, ChevronDownIcon } from '@radix-ui/react-icons'
import { ListOrdered } from 'lucide-react'
import { CheckboxPickerRow } from './CheckboxPickerRow'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'

interface NavigationProps<Key extends string | number> {
  kind: 'Sections' | 'Sequence'
  entries: { key: Key; label: string }[]
  highlighted: ReadonlySet<Key>
  dragStart: Key | null
  setDragStart: (key: Key | null) => void
  setDragCurrent: (key: Key | null) => void
  onJump: (key: Key) => void
  onToggle?: (key: Key, checked: boolean) => void
  onRange: (start: Key, end: Key) => void
}

export function ScoreNavigation<Key extends string | number>({
  kind,
  entries,
  highlighted,
  dragStart,
  setDragStart,
  setDragCurrent,
  onJump,
  onToggle,
  onRange,
}: NavigationProps<Key>) {
  if (entries.length === 0) return null

  const selected = entries.find((entry) => highlighted.has(entry.key))
  const label = selected?.label ?? kind
  const triggerLabel = selected ? `${kind}: ${label}` : kind
  const menu = (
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
          <span>{onToggle ? kind : label}</span>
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

  const clearDrag = () => {
    setDragStart(null)
    setDragCurrent(null)
  }
  const startDrag = (key: Key) => {
    setDragStart(key)
    setDragCurrent(key)
    onJump(key)
  }
  const extendDrag = (key: Key) => {
    if (dragStart === null) return
    setDragCurrent(key)
    onRange(dragStart, key)
  }
  return (
    <>
      {menu}
      <div
        role="toolbar"
        aria-label={kind}
        className="workspace-toolbar-sections"
        onMouseDown={(event) => event.preventDefault()}
        onMouseUp={clearDrag}
        onMouseLeave={clearDrag}
        onTouchMove={(event) => {
          const touch = event.touches[0]
          if (!touch) return
          const button = document
            .elementFromPoint(touch.clientX, touch.clientY)
            ?.closest<HTMLButtonElement>('.section-jump-btn')
          if (!button || !event.currentTarget.contains(button)) return
          const key = entries.find(
            ({ key }) =>
              String(key) ===
              (button.dataset.sequenceIndex ?? button.dataset.sectionLabel),
          )?.key
          if (key !== undefined) extendDrag(key)
        }}
        onTouchEnd={clearDrag}
        onTouchCancel={clearDrag}
      >
        {entries.map(({ key, label }) => (
          <button
            key={key}
            type="button"
            data-section-label={kind === 'Sections' ? key : undefined}
            data-sequence-index={kind === 'Sequence' ? key : undefined}
            className={
              highlighted.has(key)
                ? 'section-jump-btn section-jump-btn--dragging'
                : 'section-jump-btn'
            }
            aria-pressed={highlighted.has(key)}
            onMouseDown={(event) => {
              if (event.button === 0) startDrag(key)
            }}
            onMouseEnter={() => extendDrag(key)}
            onTouchStart={() => startDrag(key)}
            onClick={(event) => {
              if (event.detail === 0) onJump(key)
            }}
          >
            {label}
          </button>
        ))}
      </div>
    </>
  )
}
