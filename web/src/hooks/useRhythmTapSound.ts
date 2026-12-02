import { useCallback, useEffect, useRef } from 'react'
import type { RhythmPlayback } from '../poentaroWasm'

function createStickClick(context: AudioContext) {
  const buffer = context.createBuffer(
    1,
    Math.ceil(context.sampleRate * 0.055),
    context.sampleRate,
  )
  const samples = buffer.getChannelData(0)
  for (let index = 0; index < samples.length; index++) {
    const time = index / context.sampleRate
    const attack = Math.min(1, time / 0.0006)
    const impact = (Math.random() * 2 - 1) * Math.exp(-time * 480)
    const wood =
      (Math.sin(2 * Math.PI * 1750 * time) +
        0.5 * Math.sin(2 * Math.PI * 3100 * time)) *
      Math.exp(-time * 140)
    samples[index] = attack * (0.22 * impact + 0.16 * wood)
  }
  return buffer
}

interface ClickInstrument {
  context: AudioContext
  buffer: AudioBuffer
}

function scheduleClick({ context, buffer }: ClickInstrument, at: number) {
  const source = context.createBufferSource()
  source.buffer = buffer
  source.connect(context.destination)
  source.onended = () => source.disconnect()
  source.start(at)
  return source
}

interface ScheduledTake {
  sources: AudioBufferSourceNode[]
  timer: ReturnType<typeof setTimeout>
}

function cancelTake(take: ScheduledTake | null) {
  if (!take) return
  clearTimeout(take.timer)
  for (const source of take.sources) source.stop()
}

export function useRhythmTapSound() {
  const sound = useRef<ClickInstrument | null>(null)
  const scheduled = useRef<ScheduledTake | null>(null)

  useEffect(
    () => () => {
      cancelTake(scheduled.current)
      scheduled.current = null
      const current = sound.current
      sound.current = null
      if (current) void current.context.close().catch(() => {})
    },
    [],
  )

  const prepare = useCallback(() => {
    if (!sound.current && typeof AudioContext !== 'undefined') {
      const context = new AudioContext()
      sound.current = { context, buffer: createStickClick(context) }
    }
    void sound.current?.context.resume().catch(() => {})
    return sound.current
  }, [])

  const stopTake = useCallback(() => {
    cancelTake(scheduled.current)
    scheduled.current = null
  }, [])

  const playTake = useCallback(
    (playback: RhythmPlayback, elapsed: number) => {
      stopTake()
      const current = sound.current
      if (!current) return
      const start = current.context.currentTime
      const sources = Array.from(playback.onsetsSeconds).flatMap((onset) => {
        const delay = onset - elapsed
        return delay >= -0.05
          ? [scheduleClick(current, start + Math.max(0, delay))]
          : []
      })
      scheduled.current = {
        sources,
        timer: setTimeout(
          () => {
            scheduled.current = null
          },
          Math.max(0, playback.durationSeconds - elapsed) * 1000 +
            current.buffer.duration * 1000,
        ),
      }
    },
    [stopTake],
  )

  return {
    prepare,
    stopTake,
    playTake,
    play() {
      const current = sound.current
      if (current?.context.state !== 'running') return
      scheduleClick(current, current.context.currentTime)
    },
  }
}
