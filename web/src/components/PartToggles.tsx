import { ChevronDownIcon } from '@radix-ui/react-icons'
import { Headphones, Layers } from 'lucide-react'
import type { PartInfo } from '../types'
import { CheckboxPickerRow } from './CheckboxPickerRow'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'
import './PartToggles.css'

interface PartTogglesProps {
  parts: PartInfo[]
  hiddenParts: ReadonlySet<string>
  soloedParts: ReadonlySet<string>
  onPartToggle: (abbreviation: string, enabled: boolean) => void
  onPartSelectOnly: (abbreviation: string) => void
  onSoloToggle: (abbreviation: string, soloed: boolean) => void
}

export function PartToggles({
  parts,
  hiddenParts,
  soloedParts,
  onPartToggle,
  onPartSelectOnly,
  onSoloToggle,
}: PartTogglesProps) {
  if (parts.length === 0) return null

  return (
    <ResponsiveMenu.Root>
      <ResponsiveMenu.Trigger asChild>
        <TooltipButton
          type="button"
          className="preview-export-btn"
          aria-label="Parts"
          tooltip="Parts"
        >
          <Layers size={16} aria-hidden="true" />
          <span>Parts</span>
          <ChevronDownIcon className="export-menu-caret" aria-hidden="true" />
        </TooltipButton>
      </ResponsiveMenu.Trigger>
      <ResponsiveMenu.Content
        className="export-menu-list part-toggles"
        align="start"
        sideOffset={4}
        title="Parts"
      >
        {parts.map(({ abbreviation, displayName }) => {
          const visible = !hiddenParts.has(abbreviation)
          const soloed = soloedParts.has(abbreviation)
          return (
            <CheckboxPickerRow
              key={abbreviation}
              label={`${displayName} (${abbreviation})`}
              checkboxLabel={`Show ${abbreviation}`}
              checked={visible}
              onSelect={() => onPartSelectOnly(abbreviation)}
              onCheckedChange={(checked) => onPartToggle(abbreviation, checked)}
            >
              <ResponsiveMenu.CheckboxItem
                className="export-menu-item part-toggle-button part-toggle-button--solo"
                label={`Solo ${abbreviation}`}
                checked={soloed}
                onCheckedChange={(checked) =>
                  onSoloToggle(abbreviation, checked)
                }
              >
                <Headphones size={16} aria-hidden="true" />
              </ResponsiveMenu.CheckboxItem>
            </CheckboxPickerRow>
          )
        })}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
