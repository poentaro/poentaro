import { useCallback, useEffect, useRef } from 'react'
import type { RhythmRecordingTail } from '../poentaroWasm'
import { useRhythmTapSound } from './useRhythmTapSound'

interface RecordingContinuation {
  read: () => number
  metronome: AudioBufferSourceNode | undefined
}

function loopMetronome(
  context: AudioContext,
  tail: RhythmRecordingTail,
  elapsed: number,
) {
  const loop = context.createBuffer(
    1,
    Math.max(1, Math.round(context.sampleRate * tail.measureSeconds)),
    context.sampleRate,
  )
  const samples = loop.getChannelData(0)
  const tickLength = Math.ceil(context.sampleRate * 0.045)
  tail.clickOffsetsSeconds.forEach((offset, index) => {
    const start = Math.round(offset * context.sampleRate)
    const frequency = index === 0 ? 1040 : 700
    for (let sample = 0; sample < tickLength; sample++) {
      const time = sample / context.sampleRate
      const tick =
        Math.sin(2 * Math.PI * frequency * time) * Math.exp(-time * 115) * 0.16
      const position = (start + sample) % samples.length
      samples[position] = (samples[position] ?? 0) + tick
    }
  })
  const node = context.createBufferSource()
  node.buffer = loop
  node.loop = true
  node.connect(context.destination)
  node.onended = () => node.disconnect()
  node.start(0, elapsed % loop.duration)
  return node
}

export function useRhythmRecordingClock(
  audio: HTMLAudioElement | null,
  countIn: number,
  tail: RhythmRecordingTail | undefined,
  metronome: boolean,
) {
  const { prepare, play } = useRhythmTapSound()
  const continuation = useRef<RecordingContinuation | undefined>(undefined)
  const instrument = useRef<ReturnType<typeof prepare>>(null)
  const stop = useCallback(() => {
    continuation.current?.metronome?.stop()
    continuation.current = undefined
  }, [])
  useEffect(() => stop, [stop])

  useEffect(() => {
    if (!audio || !tail) return
    let frame = 0
    const continueRecording = () => {
      if (continuation.current) return
      const elapsed = Math.max(
        0,
        audio.currentTime - countIn - tail.startSeconds,
      )
      const startedAt = performance.now()
      continuation.current = {
        read: () =>
          tail.startSeconds + elapsed + (performance.now() - startedAt) / 1000,
        metronome:
          metronome && instrument.current
            ? loopMetronome(instrument.current.context, tail, elapsed)
            : undefined,
      }
    }
    const watchBoundary = () => {
      if (!audio.paused && audio.currentTime - countIn >= tail.startSeconds) {
        continueRecording()
      } else {
        frame = requestAnimationFrame(watchBoundary)
      }
    }
    frame = requestAnimationFrame(watchBoundary)
    audio.addEventListener('ended', continueRecording)
    return () => {
      cancelAnimationFrame(frame)
      audio.removeEventListener('ended', continueRecording)
    }
  }, [audio, countIn, tail, metronome])

  return {
    start() {
      stop()
      instrument.current = prepare()
    },
    stop,
    continues: () => continuation.current !== undefined,
    tap() {
      const onset =
        continuation.current?.read() ??
        (audio && !audio.paused ? audio.currentTime - countIn : undefined)
      if (onset === undefined || onset < -0.05) return
      play()
      return Math.max(0, onset)
    },
  }
}
