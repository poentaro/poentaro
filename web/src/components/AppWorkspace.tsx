import * as Tooltip from '@radix-ui/react-tooltip'
import { AlignLeft, ChevronDown, ChevronUp } from 'lucide-react'
import { useEffect, useState } from 'react'
import { MOBILE_BREAKPOINT_QUERY, useMediaQuery } from '../hooks/useMediaQuery'
import { useSelectionPitchDescription } from '../hooks/useSelectionPitchDescription'
import type { EditorSelection } from '../types'
import { staffClefFor } from '../worker/staffClef'
import type { AppWorkspaceProps } from './AppWorkspace.types'
import { EditMetadataModal } from './EditMetadataModal'
import { Editor } from './Editor'
import { EditorToolbarButton } from './EditorToolbarButton'
import { EditPartsModal } from './EditPartsModal'
import { FileLoadingIndicator } from './FileLoadingIndicator'
import { NotationToggle } from './NotationToggle'
import { PageViewToggle } from './PageViewToggle'
import { PitchDrawer } from './PitchDrawer'
import { Preview } from './Preview'
import { PreviewFullscreenButton } from './PreviewFullscreenButton'
import { PartFocusEditor } from './partFocus/PartFocusEditor'
import { type FocusedPart, PartFocusMenu } from './partFocus/PartFocusMenu'
import { ScoreOrderToggle } from './ScoreOrderToggle'
import { SlurIcon } from './SlurIcon'
import { TieIcon } from './TieIcon'
import { useScoreInputControls as useScoreInput } from './useScoreInputControls'
export function AppWorkspace(props: AppWorkspaceProps) {
  const {
    editorCollapsed,
    setEditorCollapsed,
    hideEditor,
    fileSwitchLoading,
    editorRef,
    partFocusHandleRef,
    fileId,
    source,
    handleSourceChange,
    handleFormatScore,
    handleEditSelection,
    describeSelection,
    readOnly,
    diagnostics,
    diagnosticViewZones,
    measureSpans,
    setSelectedLineRange,
    notifySelection,
    setEditPartsOpen,
    setEditMetadataOpen,
    forceSave,
    measureAudioPlaying,
    stopMeasurePlayback,
    selectedMeasureRange,
    measureAudioGenerating,
    soundfontReady,
    playSelectedMeasures,
    notePlaybackSelectionActive,
    playNoteSelection,
    editPartsOpen,
    partDeclarations,
    parts,
    handlePartDeclarationChange,
    handleShiftPartOctave,
    previewInstrument,
    previewPercussion,
    stopPreviewInstrument,
    previewAudioPlaying,
    editMetadataOpen,
    parsedMetadata,
    metadataPresetName,
    handleMetadataFieldChange,
    documents,
    highlightedDocuments,
    rendering,
    handleSectionJump,
    handleNoteRangeSelect,
    handleEditorSelectionChange,
    selectedNoteCells,
    selectedNoteByteRanges,
    noteSpans,
    handleLyricRangeSelect,
    handleLyricEditorSelectionChange,
    selectedLyricCells,
    lyricSpans,
    handleMeasureRangeSelect,
    audioGenerating,
    wavUrl,
    wavFilename,
    mp3Exporting,
    mp3Url,
    mp3Filename,
    onRequestAudioDownload,
    noteTimings,
    measureAudioNoteTimings,
    measureAudioElement,
    noPartsSelected,
    staffNotation,
    previewLayout,
    partToggles,
    onPartFocusDraftChange,
  } = props
  const staffView = staffClefFor(staffNotation.notation) !== undefined
  const { fullscreen: previewFullscreen, setFullscreen } = previewLayout
  const [editorPaneEl, setEditorPaneEl] = useState<HTMLDivElement | null>(null)
  // The editor's current selection, in byte offsets — `null` for a plain
  // caret (nothing to shift), tracked purely to enable/disable the "Octave
  // up"/"Octave down" toolbar buttons and supply their byte ranges on click.
  // A disjoint list, not one min/max range: a Monaco multicursor selection
  // (e.g. clicking a part label, which selects that part's notes across
  // every measure in its system) is generally disjoint, so collapsing it to
  // a single span would sweep in unrelated notes/parts sitting between the
  // disjoint pieces.
  const [selectionByteRanges, setSelectionByteRanges] = useState<
    EditorSelection[] | null
  >(null)
  const [previewSelectionPending, setPreviewSelectionPending] = useState(false)
  const [focusedPart, setFocusedPart] = useState<FocusedPart | null>(null)
  const scoreInput = useScoreInput(props, selectionByteRanges, editorPaneEl)
  const describedSelection = useSelectionPitchDescription(
    // Synced/shared views never mount the editor, so its selection never
    // reports in; fall back to the preview's own note selection there.
    hideEditor
      ? selectedNoteByteRanges.length === 0
        ? null
        : selectedNoteByteRanges
      : selectionByteRanges,
    previewSelectionPending,
    describeSelection,
  )
  const isMobile = useMediaQuery(MOBILE_BREAKPOINT_QUERY)
  // Both editors report selection lines, with the part editor using its draft.
  const handleSelectionLinesChange = (
    firstLine: number,
    lastLine: number,
    isEmpty: boolean,
  ) => {
    setSelectedLineRange(null)
    notifySelection(firstLine, lastLine, isEmpty)
  }
  const handleSelectionOffsetChange = (
    ranges: EditorSelection[],
    isEmpty: boolean,
  ) => {
    // Every disjoint range is passed through, not just the primary one — a
    // multicursor selection (e.g. a clicked part label's per-measure ranges,
    // or the "shift selection octave" toolbar action's remapped ranges) must
    // keep every range's notes/lyrics highlighted, not just whichever one
    // Monaco calls the anchor.
    handleEditorSelectionChange(ranges)
    handleLyricEditorSelectionChange(ranges)
    setSelectionByteRanges(isEmpty ? null : ranges)
  }
  const previewCollapsed =
    isMobile && !hideEditor && !editorCollapsed && !previewFullscreen
  // The divider chevron points vertically when the panes stack on mobile.
  const toggleIconRotationDeg = isMobile
    ? editorCollapsed
      ? -90
      : 90
    : editorCollapsed
      ? 180
      : 0

  useEffect(() => {
    if (window.matchMedia(MOBILE_BREAKPOINT_QUERY).matches) {
      setEditorCollapsed(() => true)
    }
  }, [setEditorCollapsed])
  return (
    <main className="workspace" data-preview-fullscreen={previewFullscreen}>
      {scoreInput.dialog}
      <section
        className={`pane pane--editor pane--collapsible${editorCollapsed ? ' pane--editor-collapsed' : ''}`}
      >
        <div className="editor-layout" inert={fileSwitchLoading}>
          <div className="editor-main" ref={setEditorPaneEl}>
            {hideEditor ? null : (
              // Stays mounted under the part focus editor, so its model and
              // undo history survive; `inert` keeps focus out of it.
              <div className="editor-main-source" inert={focusedPart !== null}>
                <Editor
                  ref={editorRef}
                  path={fileId}
                  value={source}
                  onChange={handleSourceChange}
                  toolbar={
                    <Tooltip.Provider delayDuration={0}>
                      <EditorToolbarButton
                        label="Format score"
                        icon={<AlignLeft size={14} aria-hidden="true" />}
                        onClick={handleFormatScore}
                      />
                      <PartFocusMenu
                        source={source}
                        measureIndex={selectedMeasureRange?.revealMeasureIndex}
                        onChoose={setFocusedPart}
                      />
                      {scoreInput.buttons}
                      <EditorToolbarButton
                        label="Octave up"
                        icon={<ChevronUp size={14} aria-hidden="true" />}
                        disabled={selectionByteRanges === null}
                        onClick={() => {
                          if (selectionByteRanges === null) return
                          handleEditSelection(selectionByteRanges, {
                            kind: 'shiftOctave',
                            delta: 1,
                          })
                        }}
                      />
                      <EditorToolbarButton
                        label="Octave down"
                        icon={<ChevronDown size={14} aria-hidden="true" />}
                        disabled={selectionByteRanges === null}
                        onClick={() => {
                          if (selectionByteRanges === null) return
                          handleEditSelection(selectionByteRanges, {
                            kind: 'shiftOctave',
                            delta: -1,
                          })
                        }}
                      />
                      <EditorToolbarButton
                        label="Slur/Unslur"
                        icon={<SlurIcon size={14} />}
                        disabled={selectionByteRanges === null}
                        onClick={() => {
                          if (selectionByteRanges === null) return
                          handleEditSelection(selectionByteRanges, {
                            kind: 'toggleSlur',
                          })
                        }}
                      />
                      <EditorToolbarButton
                        label="Tie/Untie"
                        icon={<TieIcon size={14} />}
                        disabled={selectionByteRanges === null}
                        onClick={() => {
                          if (selectionByteRanges === null) return
                          handleEditSelection(selectionByteRanges, {
                            kind: 'toggleTie',
                          })
                        }}
                      />
                    </Tooltip.Provider>
                  }
                  readOnly={readOnly}
                  diagnostics={diagnostics}
                  diagnosticViewZones={diagnosticViewZones}
                  measureSpans={measureSpans}
                  onSelectionChange={handleSelectionLinesChange}
                  onSelectionOffsetChange={handleSelectionOffsetChange}
                  onEditPartsClick={() => setEditPartsOpen(true)}
                  onEditMetadataClick={() => setEditMetadataOpen(true)}
                  onForceSave={forceSave}
                  onPlayMeasure={
                    measureAudioPlaying
                      ? stopMeasurePlayback
                      : !measureAudioGenerating && soundfontReady
                        ? notePlaybackSelectionActive
                          ? playNoteSelection
                          : selectedMeasureRange !== null
                            ? playSelectedMeasures
                            : undefined
                        : undefined
                  }
                />
              </div>
            )}
            <EditPartsModal
              open={editPartsOpen}
              onOpenChange={setEditPartsOpen}
              partDeclarations={partDeclarations}
              allParts={parts}
              onPartDeclarationChange={handlePartDeclarationChange}
              onShiftPartOctave={handleShiftPartOctave}
              previewInstrument={previewInstrument}
              previewPercussion={previewPercussion}
              stopPreviewInstrument={stopPreviewInstrument}
              previewAudioPlaying={previewAudioPlaying}
            />
            {focusedPart !== null && !hideEditor && (
              <PartFocusEditor
                fileId={fileId}
                source={source}
                part={focusedPart.part}
                initialStream={focusedPart.stream}
                writtenLines={focusedPart.writtenLines}
                initialCursorOffset={focusedPart.initialCursorOffset}
                partToggles={partToggles}
                onDraftChange={onPartFocusDraftChange}
                onApply={(newSource) => {
                  editorRef.current?.replaceContent(newSource)
                  setFocusedPart(null)
                }}
                onCancel={() => setFocusedPart(null)}
                handleRef={partFocusHandleRef}
                onSelectionChange={handleSelectionLinesChange}
                onSelectionOffsetChange={handleSelectionOffsetChange}
              />
            )}
            <EditMetadataModal
              open={editMetadataOpen}
              onOpenChange={setEditMetadataOpen}
              metadata={parsedMetadata}
              presetName={metadataPresetName}
              onFieldChange={handleMetadataFieldChange}
              container={editorPaneEl}
            />
          </div>
        </div>
        {fileSwitchLoading && <FileLoadingIndicator />}
      </section>
      <div className="pane-divider">
        {hideEditor ? null : (
          <div className="pane-divider-toggles">
            <button
              type="button"
              className="pane-divider-toggle"
              onClick={() => setEditorCollapsed((collapsed) => !collapsed)}
              title={editorCollapsed ? 'Show editor' : 'Hide editor'}
              aria-label={editorCollapsed ? 'Show editor' : 'Hide editor'}
            >
              <span
                className="pane-divider-toggle-icon"
                style={{
                  transform: `rotate(${toggleIconRotationDeg}deg)`,
                }}
                aria-hidden="true"
              >
                ‹
              </span>
            </button>
          </div>
        )}
      </div>
      <section
        className={`pane pane--preview pane--collapsible${previewCollapsed ? ' pane--preview-collapsed' : ''}`}
      >
        <div className="preview-pane-content" inert={fileSwitchLoading}>
          <Preview
            documents={documents}
            scoreOrder={previewLayout.scoreOrder}
            floatingControls={
              <>
                <PageViewToggle
                  view={previewLayout.view}
                  onChange={previewLayout.setView}
                  disabled={previewFullscreen}
                />
                <NotationToggle
                  notation={staffNotation.notation}
                  onChange={staffNotation.setNotation}
                />
                <ScoreOrderToggle layout={previewLayout} />
                <PreviewFullscreenButton
                  fullscreen={previewFullscreen}
                  onToggle={() => setFullscreen(!previewFullscreen)}
                />
              </>
            }
            maxView={previewLayout.view === 'max'}
            onPagesWidthChange={previewLayout.setContainerWidth}
            staffScore={staffView ? staffNotation.score : null}
            highlightedDocuments={highlightedDocuments}
            rendering={
              !fileSwitchLoading &&
              (staffView ? staffNotation.loading : rendering)
            }
            onSectionLabelClick={handleSectionJump}
            onNoteRangeSelect={handleNoteRangeSelect}
            selectedNoteCells={selectedNoteCells}
            noteSpans={noteSpans}
            onLyricRangeSelect={handleLyricRangeSelect}
            selectedLyricCells={selectedLyricCells}
            lyricSpans={lyricSpans}
            onMeasureRangeSelect={handleMeasureRangeSelect}
            selectedMeasureRange={selectedMeasureRange}
            audioGenerating={audioGenerating}
            wavUrl={wavUrl}
            wavFilename={wavFilename}
            mp3Exporting={mp3Exporting}
            mp3Url={mp3Url}
            mp3Filename={mp3Filename}
            onRequestAudioDownload={onRequestAudioDownload}
            noteTimings={noteTimings}
            measureAudioNoteTimings={measureAudioNoteTimings}
            measureAudioElement={measureAudioElement}
            emptyMessage={
              noPartsSelected
                ? 'No parts selected.'
                : ((staffView ? staffNotation.error : null) ??
                  'No preview yet.')
            }
            onPendingSecondClickChange={setPreviewSelectionPending}
          />
          <PitchDrawer described={describedSelection} />
        </div>
        {fileSwitchLoading && <FileLoadingIndicator />}
      </section>
    </main>
  )
}
