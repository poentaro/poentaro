import * as R from 'remeda'
import type { VideoShape } from '../poentaroWasm'

interface ThumbnailLayout {
  width: number
  height: number
  lines: number
  notes: number
}

const LAYOUTS: Record<VideoShape, ThumbnailLayout> = {
  portrait: { width: 54, height: 96, lines: 5, notes: 4 },
  landscape: { width: 96, height: 54, lines: 2, notes: 8 },
}

const MARGIN = 7
const TITLE_HEIGHT = 9
const LINE_HEIGHT = 15
const NOTE_WIDTH = 10
/** The note lit up, on the first line. */
const PLAYING_NOTE = 1

/** A sketch of one frame: the title, then lines of numbered notes above
 * their words, with one note lit up. */
export function VideoShapeThumbnail({ shape }: { shape: VideoShape }) {
  const { width, height, lines, notes } = LAYOUTS[shape]
  const lineTop = (line: number) => MARGIN + TITLE_HEIGHT + line * LINE_HEIGHT
  const noteLeft = (note: number) => MARGIN + note * NOTE_WIDTH
  return (
    <svg
      width={width * 1.25}
      height={height * 1.25}
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
    >
      <rect
        x={0.75}
        y={0.75}
        width={width - 1.5}
        height={height - 1.5}
        rx={4}
        fill="#fff"
        stroke="currentColor"
        strokeWidth={1.5}
      />
      <rect
        x={width / 2 - 10}
        y={MARGIN}
        width={20}
        height={3}
        rx={1.5}
        fill="#1a1a1a"
      />
      <rect
        x={noteLeft(PLAYING_NOTE)}
        y={lineTop(0) - 1}
        width={NOTE_WIDTH}
        height={LINE_HEIGHT - 2}
        fill="rgba(220, 38, 38, 0.25)"
      />
      {R.range(0, lines).map((line) =>
        R.range(0, notes).map((note) => (
          <g key={`${line}-${note}`}>
            <text
              x={noteLeft(note) + NOTE_WIDTH / 2}
              y={lineTop(line) + 6}
              fontSize={7}
              textAnchor="middle"
              fill="#1a1a1a"
            >
              {((line * 3 + note * 2) % 7) + 1}
            </text>
            <rect
              x={noteLeft(note) + 3}
              y={lineTop(line) + 8.5}
              width={NOTE_WIDTH - 6}
              height={1.5}
              fill="#9ca3af"
            />
          </g>
        )),
      )}
    </svg>
  )
}
