import { ChevronDownIcon } from '@radix-ui/react-icons'
import { Eye, EyeOff, HeadphoneOff, Headphones, Layers } from 'lucide-react'
import type { PartInfo } from '../types'
import { ResponsiveMenu } from './ResponsiveMenu'
import { TooltipButton } from './ToolbarTooltip'
import './PartToggles.css'

interface PartTogglesProps {
  parts: PartInfo[]
  hiddenParts: ReadonlySet<string>
  soloedParts: ReadonlySet<string>
  onPartToggle: (abbreviation: string, enabled: boolean) => void
  onAllPartsToggle: (shown: boolean) => void
  onAllSoloToggle: (soloed: boolean) => void
  onSoloToggle: (abbreviation: string, soloed: boolean) => void
}

export function PartToggles({
  parts,
  hiddenParts,
  soloedParts,
  onPartToggle,
  onSoloToggle,
  onAllPartsToggle,
  onAllSoloToggle,
}: PartTogglesProps) {
  if (parts.length === 0) return null

  const actions = [
    { label: 'Show all', Icon: Eye, run: () => onAllPartsToggle(true) },
    { label: 'Hide all', Icon: EyeOff, run: () => onAllPartsToggle(false) },
    { label: 'Solo all', Icon: Headphones, run: () => onAllSoloToggle(true) },
    {
      label: 'Unsolo all',
      Icon: HeadphoneOff,
      run: () => onAllSoloToggle(false),
    },
  ]
  return (
    <ResponsiveMenu.Root modal>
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
        <fieldset className="part-toggle-actions" aria-label="All parts">
          {actions.map(({ label, Icon, run }) => (
            <ResponsiveMenu.Item
              key={label}
              className="export-menu-item part-toggle-button"
              label={label}
              onSelect={run}
              keepOpen
            >
              <Icon size={16} aria-hidden="true" />
            </ResponsiveMenu.Item>
          ))}
        </fieldset>
        {parts.map(({ abbreviation, displayName }) => {
          const visible = !hiddenParts.has(abbreviation)
          const soloed = soloedParts.has(abbreviation)
          const VisibilityIcon = visible ? Eye : EyeOff
          return (
            <div className="part-toggle-row" key={abbreviation}>
              <span className="part-toggle-name">{displayName}</span>
              <span className="part-toggle-abbr">{abbreviation}</span>
              <ResponsiveMenu.CheckboxItem
                className="export-menu-item part-toggle-button part-toggle-button--show"
                label={`Show ${abbreviation}`}
                tooltip={`Show ${displayName}`}
                checked={visible}
                onCheckedChange={(checked) =>
                  onPartToggle(abbreviation, checked)
                }
              >
                <VisibilityIcon size={16} aria-hidden="true" />
              </ResponsiveMenu.CheckboxItem>
              <ResponsiveMenu.CheckboxItem
                className="export-menu-item part-toggle-button part-toggle-button--solo"
                label={`Solo ${abbreviation}`}
                tooltip={`Solo ${displayName}`}
                checked={soloed}
                onCheckedChange={(checked) =>
                  onSoloToggle(abbreviation, checked)
                }
              >
                <Headphones size={16} aria-hidden="true" />
              </ResponsiveMenu.CheckboxItem>
            </div>
          )
        })}
      </ResponsiveMenu.Content>
    </ResponsiveMenu.Root>
  )
}
