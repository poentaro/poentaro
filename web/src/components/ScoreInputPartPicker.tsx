import { CheckIcon, ChevronDownIcon } from '@radix-ui/react-icons'
import type { PartDeclaration } from '../poentaroWasm'
import { ResponsiveMenu } from './ResponsiveMenu'

interface ScoreInputPartPickerProps {
  parts: PartDeclaration[]
  value: string
  onChange: (part: string) => void
}

export function ScoreInputPartPicker({
  parts,
  value,
  onChange,
}: ScoreInputPartPickerProps) {
  return (
    <ResponsiveMenu.Root>
      <ResponsiveMenu.Trigger asChild>
        <button
          type="button"
          className="preview-export-btn"
          disabled={!parts.length}
        >
          Part ·{' '}
          {parts.find(({ abbreviation }) => abbreviation === value)
            ?.displayName ?? 'No melodic parts'}
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </button>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content
        title="Target part"
        className="export-menu-list"
        align="start"
        sideOffset={4}
      >
        {parts.map(({ abbreviation, displayName }) => (
          <ResponsiveMenu.Item
            key={abbreviation}
            className="export-menu-item notation-toggle-item"
            onSelect={() => onChange(abbreviation)}
          >
            {displayName} [{abbreviation}]
            {abbreviation === value && (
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
