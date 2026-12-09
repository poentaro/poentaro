import { CheckboxIcon, SquareIcon } from '@radix-ui/react-icons'
import type { ReactNode } from 'react'
import { ResponsiveMenu } from './ResponsiveMenu'
import './CheckboxPickerRow.css'

export function CheckboxPickerRow({
  label,
  checkboxLabel = `Include ${label}`,
  checked,
  onSelect,
  onCheckedChange,
  children,
}: {
  label: string
  checkboxLabel?: string
  checked: boolean
  onSelect: () => void
  onCheckedChange: (checked: boolean) => void
  children?: ReactNode
}) {
  const Icon = checked ? CheckboxIcon : SquareIcon
  return (
    <div className="checkbox-picker-row">
      <ResponsiveMenu.Item className="export-menu-item" onSelect={onSelect}>
        {label}
      </ResponsiveMenu.Item>
      <ResponsiveMenu.CheckboxItem
        className="export-menu-item checkbox-picker-toggle"
        label={checkboxLabel}
        checked={checked}
        onCheckedChange={onCheckedChange}
      >
        <Icon aria-hidden="true" />
      </ResponsiveMenu.CheckboxItem>
      {children}
    </div>
  )
}
