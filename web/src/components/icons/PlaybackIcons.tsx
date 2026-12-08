/** Solid (filled) playback glyphs.
 *
 * `@radix-ui/react-icons`'s PlayIcon/PauseIcon render as
 * hollow outlines (an evenodd double-path trick), matching that set's
 * line-icon style. Radix has no filled variant for these, so these are
 * small hand-drawn solid replacements on the same 15x15 grid.
 */

interface PlaybackIconProps {
  className?: string
}

export function PlayIcon({ className }: PlaybackIconProps) {
  return (
    <svg
      className={className}
      width="15"
      height="15"
      viewBox="0 0 15 15"
      fill="currentColor"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <path d="M3.5 2.25C3.5 1.87 3.92 1.64 4.24 1.85L12.24 7.1C12.53 7.29 12.53 7.71 12.24 7.9L4.24 13.15C3.92 13.36 3.5 13.13 3.5 12.75V2.25Z" />
    </svg>
  )
}

export function PauseIcon({ className }: PlaybackIconProps) {
  return (
    <svg
      className={className}
      width="15"
      height="15"
      viewBox="0 0 15 15"
      fill="currentColor"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <rect x="3.5" y="2" width="3" height="11" rx="1" />
      <rect x="8.5" y="2" width="3" height="11" rx="1" />
    </svg>
  )
}

export function MetronomeIcon({ className }: PlaybackIconProps) {
  return (
    <svg
      className={className}
      width="15"
      height="15"
      viewBox="0 0 15 15"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.2"
      strokeLinecap="round"
      strokeLinejoin="round"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <path d="M4.6 1.75H10.4L12.25 13.25H2.75Z" />
      <path d="M7.5 10.25L9.6 4.4" />
    </svg>
  )
}
