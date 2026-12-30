import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useMemo,
  useState,
} from 'react'
import { Drawer } from 'vaul'
import { MOBILE_BREAKPOINT_QUERY, useMediaQuery } from '../hooks/useMediaQuery'
import { ToolbarTooltip, TooltipButton } from './ToolbarTooltip'
import './ResponsiveMenu.css'

/**
 * A dropdown menu that renders as a Radix `DropdownMenu` on desktop and, on
 * narrow viewports, as a `vaul` bottom sheet with larger touch targets.
 * Mirrors just the slice of the `DropdownMenu` API this codebase
 * actually uses (`Root`/`Trigger`/`Content`/`Item`/`Label`), so call sites
 * that already use `DropdownMenu` can switch over with a find/replace.
 */

interface ResponsiveMenuContextValue {
  isMobile: boolean
  setOpen: (open: boolean) => void
}

/** Where menu content is portaled to (default: `document.body`). A menu
 * opened from inside a modal Radix `Dialog` must render inside the dialog:
 * the dialog's focus trap would otherwise yank focus out of the menu and
 * dismiss it at once. */
export const ResponsiveMenuContainerContext = createContext<
  HTMLElement | null | undefined
>(undefined)

const ResponsiveMenuContext = createContext<ResponsiveMenuContextValue | null>(
  null,
)

function useResponsiveMenuContext(component: string) {
  const context = useContext(ResponsiveMenuContext)
  if (!context) {
    throw new Error(
      `<ResponsiveMenu.${component}> must be used inside <ResponsiveMenu.Root>`,
    )
  }
  return context
}

interface RootProps {
  open?: boolean
  onOpenChange?: (open: boolean) => void
  /** Forwarded to the desktop `DropdownMenu.Root` only — vaul's drawer is
   * always modal. */
  modal?: boolean
  children: ReactNode
}

function Root({
  open: openProp,
  onOpenChange,
  modal = false,
  children,
}: RootProps) {
  const isMobile = useMediaQuery(MOBILE_BREAKPOINT_QUERY)
  const [uncontrolledOpen, setUncontrolledOpen] = useState(false)
  const open = openProp ?? uncontrolledOpen

  const setOpen = useCallback(
    (next: boolean) => {
      if (openProp === undefined) setUncontrolledOpen(next)
      onOpenChange?.(next)
    },
    [openProp, onOpenChange],
  )

  const contextValue = useMemo<ResponsiveMenuContextValue>(
    () => ({ isMobile, setOpen }),
    [isMobile, setOpen],
  )

  return (
    <ResponsiveMenuContext.Provider value={contextValue}>
      {isMobile ? (
        <Drawer.Root open={open} onOpenChange={setOpen}>
          {children}
        </Drawer.Root>
      ) : (
        <DropdownMenu.Root modal={modal} open={open} onOpenChange={setOpen}>
          {children}
        </DropdownMenu.Root>
      )}
    </ResponsiveMenuContext.Provider>
  )
}

interface TriggerProps {
  asChild?: boolean
  children: ReactNode
}

function Trigger({ asChild, children }: TriggerProps) {
  const { isMobile } = useResponsiveMenuContext('Trigger')
  return isMobile ? (
    <Drawer.Trigger asChild={asChild}>{children}</Drawer.Trigger>
  ) : (
    <DropdownMenu.Trigger asChild={asChild}>{children}</DropdownMenu.Trigger>
  )
}

interface ContentProps {
  className?: string
  align?: 'start' | 'center' | 'end'
  sideOffset?: number
  /** Heading for the drawer this renders as on mobile, so the viewer knows
   * which menu they're in without the trigger button visible behind it;
   * unused on desktop, where the trigger stays right next to the menu. */
  title: string
  children: ReactNode
}

function Content({
  className,
  align,
  sideOffset,
  title,
  children,
}: ContentProps) {
  const { isMobile, setOpen } = useResponsiveMenuContext('Content')
  const container = useContext(ResponsiveMenuContainerContext) ?? undefined
  const hasTouch = useMediaQuery('(pointer: coarse)')

  if (isMobile) {
    return (
      <Drawer.Portal container={container}>
        <Drawer.Overlay className="responsive-menu-overlay" />
        <Drawer.Content className="responsive-menu-drawer">
          <div className="responsive-menu-drawer-header">
            <div className="responsive-menu-drawer-handle" aria-hidden="true" />
            <Drawer.Title className="responsive-menu-drawer-title">
              {title}
            </Drawer.Title>
          </div>
          <div
            className={`responsive-menu-drawer-body ${className ?? ''}`}
            // A mouse drag that ends on a row would also click it.
            data-vaul-no-drag={hasTouch ? undefined : ''}
          >
            {children}
          </div>
          <Drawer.Close className="preview-export-btn responsive-menu-drawer-close">
            Close
          </Drawer.Close>
        </Drawer.Content>
      </Drawer.Portal>
    )
  }

  return (
    <DropdownMenu.Portal container={container}>
      <DropdownMenu.Content
        className={className}
        align={align}
        sideOffset={sideOffset}
        onEscapeKeyDown={(event) => {
          // The containing dialog may already have prevented its own dismissal.
          if (container && event.defaultPrevented) setOpen(false)
        }}
      >
        {children}
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  )
}

interface ItemProps {
  className?: string
  disabled?: boolean
  onSelect?: () => void
  label?: string
  keepOpen?: boolean
  children: ReactNode
  /** e.g. `data-testid` — forwarded to the underlying element as-is. */
  [dataAttribute: `data-${string}`]: string | undefined
}

/** A selectable row. Icon-only actions can use a label for their tooltip. */
function Item({
  className,
  disabled = false,
  onSelect,
  label,
  keepOpen = false,
  children,
  ...rest
}: ItemProps) {
  const { isMobile, setOpen } = useResponsiveMenuContext('Item')

  if (isMobile) {
    return (
      <TooltipButton
        type="button"
        role="menuitem"
        className={className}
        disabled={disabled}
        aria-label={label}
        tooltip={label}
        onClick={() => {
          onSelect?.()
          if (!keepOpen) setOpen(false)
        }}
        {...rest}
      >
        {children}
      </TooltipButton>
    )
  }

  const item = (
    <DropdownMenu.Item
      className={className}
      disabled={disabled}
      aria-label={label}
      onSelect={(event) => {
        if (keepOpen) event.preventDefault()
        onSelect?.()
      }}
      {...rest}
    >
      {children}
    </DropdownMenu.Item>
  )
  return label ? <ToolbarTooltip label={label}>{item}</ToolbarTooltip> : item
}

interface CheckboxItemProps {
  className?: string
  label: string
  tooltip?: string
  checked: boolean
  onCheckedChange: (checked: boolean) => void
  children: ReactNode
}

/** An independent setting that keeps the menu open for further changes. */
function CheckboxItem({
  className,
  label,
  tooltip = label,
  checked,
  onCheckedChange,
  children,
}: CheckboxItemProps) {
  const { isMobile } = useResponsiveMenuContext('CheckboxItem')
  if (isMobile) {
    return (
      <TooltipButton
        type="button"
        role="menuitemcheckbox"
        aria-label={label}
        tooltip={tooltip}
        aria-checked={checked}
        className={className}
        onClick={() => onCheckedChange(!checked)}
      >
        {children}
      </TooltipButton>
    )
  }

  return (
    <ToolbarTooltip label={tooltip}>
      <DropdownMenu.CheckboxItem
        aria-label={label}
        className={className}
        checked={checked}
        onCheckedChange={onCheckedChange}
        onSelect={(event) => event.preventDefault()}
      >
        {children}
      </DropdownMenu.CheckboxItem>
    </ToolbarTooltip>
  )
}

interface LabelProps {
  className?: string
  children: ReactNode
}

function Label({ className, children }: LabelProps) {
  const { isMobile } = useResponsiveMenuContext('Label')
  return isMobile ? (
    <div className={className}>{children}</div>
  ) : (
    <DropdownMenu.Label className={className}>{children}</DropdownMenu.Label>
  )
}

export const ResponsiveMenu = {
  Root,
  Trigger,
  Content,
  Item,
  CheckboxItem,
  Label,
}
