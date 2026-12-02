import { DotFilledIcon, KeyboardIcon } from '@radix-ui/react-icons'
import { useState } from 'react'
import { poentaroWasm } from '../poentaroWasm'
import type { EditorSelection, NoteSpan } from '../types'
import type { RhythmInputTake } from '../utils/scorePitchInput'
import { ensureWasmInit } from '../wasmInit'
import type { AppWorkspaceProps } from './AppWorkspace.types'
import { EditorToolbarButton } from './EditorToolbarButton'
import { ScoreInputDialog, type ScoreInputSelection } from './ScoreInputDialog'

export function useScoreInputControls(
  props: AppWorkspaceProps,
  selectionByteRanges: EditorSelection[] | null,
  editorPane: HTMLElement | null,
) {
  const {
    fileId,
    source,
    noteSpans,
    selectedMeasureRange,
    partDeclarations,
    editorRef,
    handleSourceChange,
    readOnly,
    soundfontReady,
    measureAudioElement,
    measureAudioCountIn,
    measureAudioGenerating,
    playScoreInputRange,
    stopMeasurePlayback,
  } = props
  const [metronomeEnabled, setMetronomeEnabled] = useState(true)
  const [scoreInput, setScoreInput] = useState<
    (ScoreInputSelection & { fileId: string; source: string }) | null
  >(null)
  const [rhythmTake, setRhythmTake] = useState<
    (RhythmInputTake & { fileId: string }) | undefined
  >()
  const activeTake =
    rhythmTake?.fileId === fileId && rhythmTake.source === source
      ? rhythmTake
      : undefined
  const isSelectedNote = ({ start: noteStart, end: noteEnd }: NoteSpan) =>
    noteStart !== undefined &&
    noteEnd !== undefined &&
    selectionByteRanges?.some(
      ({ start, end }) => start < noteEnd && end > noteStart,
    )
  const startingNote = noteSpans.find(isSelectedNote)

  const openPitch = async () => {
    await ensureWasmInit()
    const result = poentaroWasm().listPitchInputSpans(source)
    if (result.tag !== 'ok') return
    const firstTap = activeTake?.onsets[0]?.fragments[0]
    const selectedNotes = result.val.spans.filter(isSelectedNote)
    const note =
      selectedNotes[0] ??
      result.val.spans.find(
        (span) =>
          firstTap !== undefined &&
          span.partAbbreviation === activeTake?.part &&
          span.start === firstTap.startByte,
      )
    if (!note) return
    const start = note.measureIndex
    const end = selectedNotes.at(-1)?.measureIndex ?? start
    const range =
      selectedMeasureRange &&
      selectedMeasureRange.start <= start &&
      selectedMeasureRange.end >= end
        ? selectedMeasureRange
        : { start, end, revealMeasureIndex: start }
    setScoreInput({ mode: 'pitch', range, note, fileId, source })
  }

  return {
    dialog: scoreInput && scoreInput.fileId === fileId && (
      <ScoreInputDialog
        selection={scoreInput}
        editorPane={editorPane}
        source={scoreInput.source}
        partDeclarations={partDeclarations}
        audio={measureAudioElement}
        pitchInputPlayback={props.pitchInputPlayback}
        countIn={measureAudioCountIn}
        generating={measureAudioGenerating}
        soundfontReady={soundfontReady}
        onPlay={playScoreInputRange}
        onStop={stopMeasurePlayback}
        metronome={metronomeEnabled}
        onMetronomeChange={setMetronomeEnabled}
        onClose={() => setScoreInput(null)}
        rhythmTake={activeTake}
        onApply={(next, selection, take) => {
          if (source === scoreInput.source && !readOnly && next !== source) {
            editorRef.current?.replaceContentWithSelections(next, selection)
            handleSourceChange(next)
          }
          if (take && source === scoreInput.source && !readOnly) {
            setRhythmTake({ ...take, fileId })
          }
          setScoreInput(null)
        }}
      />
    ),
    buttons: (
      <>
        <EditorToolbarButton
          label="Record Rhythm"
          icon={<DotFilledIcon aria-hidden="true" />}
          disabled={readOnly || !selectedMeasureRange || !soundfontReady}
          onClick={() =>
            setScoreInput({
              mode: 'rhythm',
              range: selectedMeasureRange,
              note: startingNote,
              fileId,
              source,
            })
          }
        />
        <EditorToolbarButton
          label="Re-enter Pitches"
          icon={<KeyboardIcon aria-hidden="true" />}
          disabled={readOnly || (!selectionByteRanges && !activeTake)}
          onClick={() => void openPitch()}
        />
      </>
    ),
  }
}
