/** Four strings, two of them broken by a fretted note. Drawn in
 * lucide-react's style (24×24 viewBox, `currentColor` 2px round strokes) —
 * used by the notation switcher's "Bass tab" option. */
export function BassTabIcon({ size = 24 }: { size?: number }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M2 4h20M2 9.3h9M21 9.3h1M2 14.6h1M13 14.6h9M2 20h20" />
      <circle cx="16" cy="9.3" r="2.2" />
      <circle cx="8" cy="14.6" r="2.2" />
    </svg>
  )
}
