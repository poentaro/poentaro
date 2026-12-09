import * as Tooltip from '@radix-ui/react-tooltip'
import {
  type ComponentPropsWithoutRef,
  forwardRef,
  type ReactElement,
} from 'react'
import './EditorToolbarButton.css'

export function ToolbarTooltip({
  label,
  shortcut,
  children,
}: {
  label: string
  shortcut?: string
  children: ReactElement
}) {
  const keys = shortcut?.includes('+')
    ? shortcut.split('+')
    : [...(shortcut ?? '')]
  return (
    <Tooltip.Provider
      delayDuration={0}
      skipDelayDuration={0}
      disableHoverableContent
    >
      <Tooltip.Root>
        <Tooltip.Trigger asChild>{children}</Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content
            className="editor-toolbar-tooltip-content"
            side="top"
            sideOffset={4}
            style={{ pointerEvents: 'none', zIndex: 1200 }}
          >
            <span>{label}</span>
            {keys.length > 0 && (
              <span className="toolbar-tooltip-shortcut">
                {keys.map((key, index) => (
                  <span key={key}>
                    {index > 0 && <span aria-hidden="true">+</span>}
                    <kbd>{key}</kbd>
                  </span>
                ))}
              </span>
            )}
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  )
}

export const TooltipButton = forwardRef<
  HTMLButtonElement,
  ComponentPropsWithoutRef<'button'> & { tooltip?: string; shortcut?: string }
>(function TooltipButton({ tooltip, shortcut, ...props }, ref) {
  const button = <button {...props} ref={ref} />
  return tooltip ? (
    <ToolbarTooltip label={tooltip} shortcut={shortcut}>
      {props.disabled ? (
        <span className="toolbar-tooltip-disabled-trigger">{button}</span>
      ) : (
        button
      )}
    </ToolbarTooltip>
  ) : (
    button
  )
})
