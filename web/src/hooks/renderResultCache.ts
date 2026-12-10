import type { PageLayout, ScoreOrder, SvgDocument } from '../poentaroWasm'
import type {
  Diagnostic,
  DiagnosticViewZone,
  ResolvedPartVisibility,
} from '../types'
import type { Notation } from '../worker/messages'

/** Everything that shapes a render of the score. */
export interface RenderInputs {
  source: string
  visibility: ResolvedPartVisibility
  notation: Notation
  pageLayout: PageLayout
  scoreOrder: ScoreOrder
}

/** What a finished render puts on screen. */
export interface RenderedPreview {
  documents: SvgDocument[]
  diagnostics: Diagnostic[]
  diagnosticViewZones: DiagnosticViewZone[]
}

/** Enough for max view's two widths (editor shown and hidden) plus A4. */
const CACHED_RENDERS = 3
/** Requests the worker skipped for a newer one are never answered; only the
 * newest few can still be. */
const TRACKED_REQUESTS = 16

function keyOf(inputs: RenderInputs): string {
  return JSON.stringify([
    inputs.source,
    inputs.visibility,
    inputs.notation,
    inputs.pageLayout,
    inputs.scoreOrder,
  ])
}

function trimOldest<V>(map: Map<unknown, V>, size: number): void {
  for (const key of [...map.keys()].slice(0, -size)) map.delete(key)
}

/** The newest finished renders, kept on the page. Toggling the editor in
 * max view asks for a width rendered moments ago, or one prefetched while
 * idle, and shows it without waiting for the worker or copying its pages
 * across again. */
export class RenderResultCache {
  private readonly results = new Map<string, RenderedPreview>()
  private readonly keysById = new Map<number, string>()

  /** Remembers what request `id` renders, so its answer can be kept. */
  request(id: number, inputs: RenderInputs): void {
    this.keysById.set(id, keyOf(inputs))
    trimOldest(this.keysById, TRACKED_REQUESTS)
  }

  /** Keeps request `id`'s answer, newest last. */
  store(id: number, result: RenderedPreview): void {
    const key = this.keysById.get(id)
    if (key === undefined) return
    this.keysById.delete(id)
    this.results.delete(key)
    this.results.set(key, result)
    trimOldest(this.results, CACHED_RENDERS)
  }

  /** Forgets every render, kept or awaited: they were laid out with
   * estimated text widths, before the layout fonts arrived. */
  clear(): void {
    this.results.clear()
    this.keysById.clear()
  }

  get(inputs: RenderInputs): RenderedPreview | undefined {
    return this.results.get(keyOf(inputs))
  }
}
