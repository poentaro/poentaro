import { registerAacEncoder } from '@mediabunny/aac-encoder'
import {
  AudioSampleSink,
  AudioSampleSource,
  BufferSource,
  BufferTarget,
  CanvasSource,
  canEncodeAudio,
  canEncodeVideo,
  Input,
  Mp4OutputFormat,
  Output,
  WAVE,
} from 'mediabunny'
import type { ScoreVideo } from '../poentaroWasm'
import { FramePainter } from './framePainter'
import type { VideoProgress } from './videoProgress'

const VIDEO_BITS_PER_SECOND = 4_000_000
const AUDIO_BITS_PER_SECOND = 160_000

async function addSoundtrack(
  wav: Uint8Array,
  target: AudioSampleSource,
): Promise<void> {
  const input = new Input({ source: new BufferSource(wav), formats: [WAVE] })
  const track = await input.getPrimaryAudioTrack()
  if (!track) throw new Error('The soundtrack is empty.')
  for await (const sample of new AudioSampleSink(track).samples()) {
    await target.add(sample)
    sample.close()
  }
  target.close()
}

/** Encoders write H.264 in video range, black at 16 and white at 235, but
 * Safari labels its own as full range, and players then show white as grey. */
function labelVideoRange(meta: EncodedVideoChunkMetadata | undefined) {
  const config = meta?.decoderConfig
  if (!config?.colorSpace) return
  const { primaries, transfer, matrix } = config.colorSpace
  config.colorSpace = { primaries, transfer, matrix, fullRange: false }
}

/** `video` as an MP4 phones play: H.264 at a steady frame rate, with AAC
 * sound. */
export async function encodeVideo(
  video: ScoreVideo,
  onProgress: (progress: VideoProgress) => void,
): Promise<ArrayBuffer> {
  const canEncode = await canEncodeVideo('avc', {
    width: video.frameWidthPx,
    height: video.frameHeightPx,
    bitrate: VIDEO_BITS_PER_SECOND,
  })
  if (!canEncode) throw new Error('This browser cannot make videos.')
  if (!(await canEncodeAudio('aac'))) registerAacEncoder()

  const { framesPerSecond } = video
  const painter = new FramePainter(video)
  const target = new BufferTarget()
  const output = new Output({
    format: new Mp4OutputFormat({ fastStart: 'in-memory' }),
    target,
  })
  const frames = new CanvasSource(painter.canvas, {
    codec: 'avc',
    bitrate: VIDEO_BITS_PER_SECOND,
    keyFrameInterval: 2,
    onEncodedPacket: (_, meta) => labelVideoRange(meta),
  })
  const sound = new AudioSampleSource({
    codec: 'aac',
    bitrate: AUDIO_BITS_PER_SECOND,
  })
  output.addVideoTrack(frames, { frameRate: framesPerSecond })
  output.addAudioTrack(sound)
  await output.start()

  const frameCount = Math.ceil(video.durationS * framesPerSecond)
  const addFrames = async () => {
    let reportedS = -1
    for (let frame = 0; frame < frameCount; frame++) {
      painter.paint((frame + 0.5) / framesPerSecond)
      await frames.add(frame / framesPerSecond, 1 / framesPerSecond)
      const madeS = Math.floor(frame / framesPerSecond)
      if (madeS === reportedS) continue
      reportedS = madeS
      onProgress({ stage: 'frames', madeS, totalS: video.durationS })
    }
    frames.close()
    onProgress({ stage: 'finishing' })
  }
  await Promise.all([addSoundtrack(video.wav, sound), addFrames()])
  await output.finalize()
  if (!target.buffer) throw new Error('The video came out empty.')
  return target.buffer
}
