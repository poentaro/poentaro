import type { ScoreVideo } from '../poentaroWasm'
import { paintPage } from './pagePainter'

const CURSOR_FILL = 'rgba(220, 38, 38, 0.25)'
const TILE_HEIGHT_PX = 1024
/** Enough for the tiles one frame shows, plus the next one jumped to. */
const TILES_KEPT = 5

function context2d(canvas: OffscreenCanvas): OffscreenCanvasRenderingContext2D {
  const context = canvas.getContext('2d', { alpha: false })
  if (!context) throw new Error('This browser cannot draw the video.')
  return context
}

/** Draws any moment of `video`. The page is drawn once, in tiles that each
 * frame copies. */
export class FramePainter {
  readonly canvas: OffscreenCanvas
  private readonly video: ScoreVideo
  private readonly context: OffscreenCanvasRenderingContext2D
  private readonly tiles = new Map<number, OffscreenCanvas>()

  constructor(video: ScoreVideo) {
    this.video = video
    this.canvas = new OffscreenCanvas(video.frameWidthPx, video.frameHeightPx)
    this.context = context2d(this.canvas)
  }

  paint(seconds: number) {
    const context = this.context
    const video = this.video
    const { scale, frameWidthPx, frameHeightPx } = video
    const pageY = video.pageJumps.findLast(({ atS }) => atS <= seconds)?.y ?? 0
    const top = Math.round(pageY * scale)
    const bottom = Math.min(top + frameHeightPx, video.page.heightPt * scale)
    context.fillStyle = 'white'
    context.fillRect(0, 0, frameWidthPx, frameHeightPx)
    for (
      let index = Math.floor(top / TILE_HEIGHT_PX);
      index * TILE_HEIGHT_PX < bottom;
      index++
    )
      context.drawImage(this.tile(index), 0, index * TILE_HEIGHT_PX - top)
    context.fillStyle = CURSOR_FILL
    for (const span of video.cursorSpans) {
      if (span.startS > seconds) break
      if (span.endS <= seconds) continue
      context.fillRect(
        span.x * scale,
        span.y * scale - top,
        span.width * scale,
        span.height * scale,
      )
    }
  }

  private tile(index: number): OffscreenCanvas {
    const drawn = this.tiles.get(index)
    if (drawn) return drawn
    const { page, scale, frameWidthPx } = this.video
    const tile = new OffscreenCanvas(frameWidthPx, TILE_HEIGHT_PX)
    const context = context2d(tile)
    context.fillStyle = 'white'
    context.fillRect(0, 0, frameWidthPx, TILE_HEIGHT_PX)
    context.translate(0, -index * TILE_HEIGHT_PX)
    context.scale(scale, scale)
    paintPage(context, page)
    this.tiles.set(index, tile)
    const oldest = this.tiles.keys().next().value
    if (this.tiles.size > TILES_KEPT && oldest !== undefined)
      this.tiles.delete(oldest)
    return tile
  }
}
