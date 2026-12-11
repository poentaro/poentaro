import {
  CheckIcon,
  ChevronLeftIcon,
  ChevronRightIcon,
} from '@radix-ui/react-icons'
import type { PageSection } from '../poentaroWasm'
import { hapticTap } from '../utils/haptic'
import { ResponsiveMenu } from './ResponsiveMenu'
import type { ScreenPages } from './useScreenPages'

interface PageTurnBarProps extends ScreenPages {
  /** Each page's sections, from Rust (`svg-document.sections`); empty where
   * a page has none or the view doesn't say (staff notation). */
  pageSections: PageSection[][]
}

/** Screen view's page turns: two big buttons, sized for a finger on a
 * tablet or phone on a music stand, each naming the sections on the page it
 * turns to, and between them the page on show, which opens a picker of
 * every page. */
export function PageTurnBar({
  visiblePage,
  pageCount,
  turn,
  goTo,
  pageSections,
}: PageTurnBarProps) {
  if (visiblePage === null || pageCount < 2) return null
  const sections = (page: number) => pageSections[page] ?? []
  const isFirst = visiblePage === 0
  const isLast = visiblePage === pageCount - 1
  return (
    <nav className="page-turn-bar" aria-label="Pages">
      <PageTurnButton
        direction="previous"
        disabled={isFirst}
        sections={isFirst ? [] : sections(visiblePage - 1)}
        onClick={() => turn(-1)}
      />
      <ResponsiveMenu.Root>
        <ResponsiveMenu.Trigger asChild>
          <button
            type="button"
            className="page-turn-button page-turn-picker"
            aria-label={`Page ${visiblePage + 1} of ${pageCount}: choose a page`}
            data-testid="page-turn-picker"
          >
            <span
              className="page-turn-position"
              data-testid="page-turn-position"
            >
              {visiblePage + 1} / {pageCount}
            </span>
            <SectionList
              className="page-turn-caption"
              sections={sections(visiblePage)}
            />
          </button>
        </ResponsiveMenu.Trigger>
        <ResponsiveMenu.Content
          className="export-menu-list page-picker-list"
          align="center"
          sideOffset={4}
          title="Pages"
        >
          <div className="page-picker-pages" ref={scrollToCurrentPage}>
            {Array.from({ length: pageCount }, (_, page) => (
              <ResponsiveMenu.Item
                // biome-ignore lint/suspicious/noArrayIndexKey: a page is its index
                key={page}
                className="export-menu-item page-picker-item"
                onSelect={() => goTo(page)}
                data-testid={`page-picker-page-${page + 1}`}
                data-current-page={page === visiblePage ? 'true' : undefined}
              >
                <span className="page-picker-number">{page + 1}</span>
                <SectionList
                  className="page-picker-caption"
                  sections={sections(page)}
                />
                {page === visiblePage && (
                  <CheckIcon
                    className="notation-toggle-check"
                    aria-label="current page"
                  />
                )}
              </ResponsiveMenu.Item>
            ))}
          </div>
        </ResponsiveMenu.Content>
      </ResponsiveMenu.Root>
      <PageTurnButton
        direction="next"
        disabled={isLast}
        sections={isLast ? [] : sections(visiblePage + 1)}
        onClick={() => turn(1)}
      />
    </nav>
  )
}

/** A page's sections in order, the ones that begin on it larger and bold:
 * those are the pages to turn to for them. Nothing when it has none. */
function SectionList({
  className,
  sections,
  ...rest
}: {
  className: string
  sections: PageSection[]
  [dataAttribute: `data-${string}`]: string | undefined
}) {
  if (sections.length === 0) return null
  return (
    <span className={className} {...rest}>
      {sections.map((section, index) => (
        <span
          // biome-ignore lint/suspicious/noArrayIndexKey: sections keep their order
          key={index}
          className={
            section.startsOnPage
              ? 'page-section page-section--start'
              : 'page-section'
          }
        >
          {section.text}
        </span>
      ))}
    </span>
  )
}

/** The sections as one line of text, for a screen reader. */
const sectionsText = (sections: PageSection[]) =>
  sections.map((section) => section.text).join(' · ')

/** Opens the picker scrolled to the page on show, so a long score doesn't
 * start the list at page 1. */
function scrollToCurrentPage(list: HTMLDivElement | null) {
  list
    ?.querySelector('[data-current-page]')
    ?.scrollIntoView({ block: 'center' })
}

function PageTurnButton({
  direction,
  disabled,
  sections,
  onClick,
}: {
  direction: 'previous' | 'next'
  disabled: boolean
  sections: PageSection[]
  onClick: () => void
}) {
  const Icon = direction === 'previous' ? ChevronLeftIcon : ChevronRightIcon
  return (
    <button
      type="button"
      className={`page-turn-button page-turn-button--${direction}`}
      aria-label={`${direction === 'previous' ? 'Previous' : 'Next'} page${sections.length > 0 ? `: ${sectionsText(sections)}` : ''}`}
      data-testid={`page-turn-${direction}`}
      disabled={disabled}
      onClick={() => {
        hapticTap()
        onClick()
      }}
    >
      <Icon aria-hidden="true" />
      <SectionList
        className="page-turn-caption"
        sections={sections}
        data-testid={`page-turn-${direction}-caption`}
      />
    </button>
  )
}
