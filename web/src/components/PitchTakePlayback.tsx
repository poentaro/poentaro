import { PlayIcon, StopIcon } from '@radix-ui/react-icons'
import { useEffect, useRef, useState } from 'react'
import type { MeasureSelection, PlayScoreInputRange } from '../types'

interface PitchTakePlaybackProps {
  available: boolean
  audio: HTMLAudioElement | null
  generating: boolean
  draft: string
  part: string
  range: MeasureSelection | null
  onPlay: PlayScoreInputRange
  onStop: () => void
}

export function PitchTakePlayback({
  available,
  audio,
  generating,
  draft,
  part,
  range,
  onPlay,
  onStop,
}: PitchTakePlaybackProps) {
  const [playing, setPlaying] = useState(false)
  const playingDraft = useRef<string | null>(null)

  useEffect(() => {
    if (!playing) return
    if (draft !== playingDraft.current) onStop()
    else if (audio || generating) return
    playingDraft.current = null
    setPlaying(false)
  }, [audio, draft, generating, onStop, playing])

  useEffect(
    () => () => {
      if (playingDraft.current !== null) onStop()
    },
    [onStop],
  )

  if (!range) return null
  return (
    <button
      type="button"
      className="preview-export-btn"
      disabled={!available}
      onClick={() => {
        if (playing) {
          playingDraft.current = null
          onStop()
          setPlaying(false)
        } else {
          playingDraft.current = draft
          onPlay(range.start, range.end, false, false, { source: draft, part })
          setPlaying(true)
        }
      }}
    >
      {playing ? (
        <StopIcon aria-hidden="true" />
      ) : (
        <PlayIcon aria-hidden="true" />
      )}
      {playing ? 'Stop pitches' : 'Play pitches'}
    </button>
  )
}
