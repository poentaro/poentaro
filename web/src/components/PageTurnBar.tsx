import { ChevronLeftIcon, ChevronRightIcon } from '@radix-ui/react-icons'
import type { ScreenPages } from './useScreenPages'

/** Screen view's page turns: two big buttons, sized for a finger on a
 * tablet or phone on a music stand, either side of the page position. */
export function PageTurnBar({ visiblePage, pageCount, turn }: ScreenPages) {
  if (visiblePage === null || pageCount < 2) return null
  return (
    <nav className="page-turn-bar" aria-label="Pages">
      <button
        type="button"
        className="page-turn-button"
        aria-label="Previous page"
        data-testid="page-turn-previous"
        disabled={visiblePage === 0}
        onClick={() => turn(-1)}
      >
        <ChevronLeftIcon aria-hidden="true" />
      </button>
      <span className="page-turn-position" data-testid="page-turn-position">
        {visiblePage + 1} / {pageCount}
      </span>
      <button
        type="button"
        className="page-turn-button"
        aria-label="Next page"
        data-testid="page-turn-next"
        disabled={visiblePage === pageCount - 1}
        onClick={() => turn(1)}
      >
        <ChevronRightIcon aria-hidden="true" />
      </button>
    </nav>
  )
}
