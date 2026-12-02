import { useEffect, useRef } from 'react'

export function usePitchTone() {
  const audio = useRef<AudioContext | null>(null)

  useEffect(
    () => () => {
      const context = audio.current
      audio.current = null
      if (context) void context.close().catch(() => {})
    },
    [],
  )

  return (midi: number) => {
    if (typeof AudioContext === 'undefined') return
    audio.current ??= new AudioContext()
    const context = audio.current
    if (context.state === 'suspended') void context.resume().catch(() => {})
    const oscillator = context.createOscillator()
    const gain = context.createGain()
    const start = context.currentTime
    oscillator.type = 'triangle'
    oscillator.frequency.value = 440 * 2 ** ((midi - 69) / 12)
    gain.gain.setValueAtTime(0.001, start)
    gain.gain.exponentialRampToValueAtTime(0.16, start + 0.012)
    gain.gain.exponentialRampToValueAtTime(0.001, start + 0.22)
    oscillator.connect(gain).connect(context.destination)
    oscillator.onended = () => {
      oscillator.disconnect()
      gain.disconnect()
    }
    oscillator.start(start)
    oscillator.stop(start + 0.22)
  }
}
