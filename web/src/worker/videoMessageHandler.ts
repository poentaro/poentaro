import { poentaroWasm } from '../poentaroWasm'
import { GM_INSTRUMENTS } from '../utils/gmInstruments'
import type { VideoProgress } from '../video/videoProgress'
import { noteLabelsFor } from './noteLabels'
import type { WorkerRequest, WorkerResponse } from './poentaro.worker'
import { sing } from './singer'

export async function handleGenerateVideo(
  msg: Extract<WorkerRequest, { type: 'generateVideo' }>,
  loadedSoundfont: Uint8Array | null,
): Promise<void> {
  const fail = (message: string) =>
    postMessage({
      type: 'videoErr',
      id: msg.id,
      message,
    } satisfies WorkerResponse)
  const report = (progress: VideoProgress) =>
    postMessage({
      type: 'videoProgress',
      id: msg.id,
      progress,
    } satisfies WorkerResponse)
  if (!loadedSoundfont) {
    fail('Soundfont is not yet loaded.')
    return
  }
  try {
    const { excerpt, visibility } = msg
    const plan = excerpt
      ? poentaroWasm().singingPlanForMeasureRange(
          msg.source,
          excerpt.startIndex,
          excerpt.endIndex,
          false,
          excerpt.respectSequence,
          excerpt.sequenceEntries,
          visibility.soundingTracks,
          visibility.renderedTracks,
        )
      : poentaroWasm().singingPlan(msg.source, visibility.soundingTracks)
    if (plan) report({ stage: 'singing' })
    const vocals = await sing(plan)
    report({ stage: 'sound' })
    const result = poentaroWasm().generateVideo(
      msg.source,
      msg.visibility,
      msg.shape,
      GM_INSTRUMENTS,
      noteLabelsFor(msg.notation),
      loadedSoundfont,
      vocals,
      excerpt,
    )
    if (result.tag === 'err') {
      fail(result.val.diagnostics.map(({ message }) => message).join('\n'))
      return
    }
    const video = { ...result.val, wav: result.val.wav.slice() }
    postMessage({ type: 'video', id: msg.id, video } satisfies WorkerResponse, {
      transfer: [video.wav.buffer],
    })
  } catch (error) {
    fail(String(error))
  }
}
