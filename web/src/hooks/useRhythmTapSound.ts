import { useEffect, useRef } from 'react'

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

export function useRhythmTapSound() {
  const sound = useRef<{ context: AudioContext; buffer: AudioBuffer } | null>(
    null,
  )

  useEffect(
    () => () => {
      const current = sound.current
      sound.current = null
      if (current) void current.context.close().catch(() => {})
    },
    [],
  )

  return {
    prepare() {
      if (!sound.current && typeof AudioContext !== 'undefined') {
        const context = new AudioContext()
        sound.current = { context, buffer: createStickClick(context) }
      }
      void sound.current?.context.resume().catch(() => {})
    },
    play() {
      const current = sound.current
      if (current?.context.state !== 'running') return
      const source = current.context.createBufferSource()
      source.buffer = current.buffer
      source.connect(current.context.destination)
      source.onended = () => source.disconnect()
      source.start()
    },
  }
}
