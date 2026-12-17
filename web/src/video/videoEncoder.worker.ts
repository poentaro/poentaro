/// <reference lib="webworker" />
import { pinnedFontFaces } from '../injectFontFaces'
import type { ScoreVideo } from '../poentaroWasm'
import { encodeVideo } from './encodeVideo'
import type { VideoProgress } from './videoProgress'

export type VideoEncoderResponse =
  | { type: 'progress'; progress: VideoProgress }
  | { type: 'done'; mp4: ArrayBuffer }
  | { type: 'failed'; message: string }

/** A worker has none of the page's fonts, so it loads the same files. */
async function loadFonts(): Promise<void> {
  const { fonts } = self as unknown as WorkerGlobalScope
  await Promise.all(
    pinnedFontFaces(import.meta.env.BASE_URL).map(async (face) => {
      const font = new FontFace(face.familyName, `url("${face.url}")`)
      fonts.add(await font.load())
    }),
  )
}

/** Encodes one video; the page ends the worker to cancel. */
self.onmessage = async (event: MessageEvent<ScoreVideo>) => {
  try {
    await loadFonts()
    const mp4 = await encodeVideo(event.data, (progress) =>
      postMessage({
        type: 'progress',
        progress,
      } satisfies VideoEncoderResponse),
    )
    postMessage({ type: 'done', mp4 } satisfies VideoEncoderResponse, {
      transfer: [mp4],
    })
  } catch (error) {
    postMessage({
      type: 'failed',
      message: error instanceof Error ? error.message : String(error),
    } satisfies VideoEncoderResponse)
  }
}
