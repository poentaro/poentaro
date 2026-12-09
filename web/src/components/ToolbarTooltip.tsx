import * as Tooltip from '@radix-ui/react-tooltip'
import {
  type ComponentPropsWithoutRef,
  forwardRef,
  type ReactElement,
} from 'react'
import './EditorToolbarButton.css'

export function ToolbarTooltip({
  label,
  children,
}: {
  label: string
  children: ReactElement
}) {
  return (
    <Tooltip.Provider delayDuration={250} disableHoverableContent>
      <Tooltip.Root>
        <Tooltip.Trigger asChild>{children}</Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content
            className="editor-toolbar-tooltip-content"
            side="bottom"
            sideOffset={4}
            style={{ pointerEvents: 'none', zIndex: 1200 }}
          >
            {label}
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  )
}

export const TooltipButton = forwardRef<
  HTMLButtonElement,
  ComponentPropsWithoutRef<'button'> & { tooltip?: string }
>(function TooltipButton({ tooltip, ...props }, ref) {
  const button = <button {...props} ref={ref} />
  return tooltip ? (
    <ToolbarTooltip label={tooltip}>{button}</ToolbarTooltip>
  ) : (
    button
  )
})
