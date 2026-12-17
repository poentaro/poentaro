import { useCallback } from 'react'
import { AppHeader } from './components/AppHeader'
import { AppOverlays } from './components/AppOverlays'
import { AppWorkspace } from './components/AppWorkspace'
import { AssetLoadingBanner } from './components/AssetLoadingBanner'
import { ExportAudioToast } from './components/ExportAudioToast'
import { PartToggles } from './components/PartToggles'
import { PresetMenu } from './components/PresetMenu'
import { ScoreNavigation } from './components/ScoreNavigation'
import {
  SharedViewerNotice,
  showsSharedViewerNotice,
} from './components/SharedViewerNotice'
import { VideoExportDialog } from './components/VideoExportDialog'
import { useAppController } from './hooks/useAppController'
export default function App() {
  const {
    store,
    setStore,
    backend,
    isLoadingCloud,
    fileTextLoading,
    fileSwitchLoading,
    loadFolderText,
    cloudLoadFailure,
    saveStatus,
    saveLabel,
    autosaveDeadline,
    preference,
    switchBackend,
    refreshSaveStatus,
    editorCollapsed,
    setPartFocusDraft,
    setEditorCollapsed,
    creatingFile,
    creatingFolder,
    deletingFileName,
    duplicatingFile,
    renamingFileName,
    restoringFileName,
    fileOpError,
    setFileOpError,
    handleCreate,
    handleCreateFolder,
    handleDuplicate,
    handleRename,
    handleDelete,
    handleMoveFolder,
    handleDeleteFolder,
    handleMoveSelection,
    handleDeleteSelection,
    handleRestore,
    sharedPreview,
    syncedShareViewerActive,
    source,
    readOnly,
    syncedShare,
    fileId,
    editorRef,
    partFocusHandleRef,
    soundfont,
    fonts,
    wasm,
    soundfontReady,
    pdfFontsReady,
    partToggles,
    partTogglesMenuProps,
    presetMenuProps,
    parts,
    partDeclarations,
    documents,
    pendingDownload,
    requestDownload,
    confirmPendingDownload,
    cancelPendingDownload,
    wavUrl,
    wavFilename,
    mp3Url,
    mp3Filename,
    noteTimings,
    audioAvailable,
    pdfAvailable,
    pdfExporting,
    diagnostics,
    diagnosticViewZones,
    rendering,
    audioGenerating,
    exportPdf,
    splitPdfExporting,
    exportSplitPdf,
    midiAvailable,
    midiExporting,
    exportMidi,
    splitMidiExporting,
    exportSplitMidi,
    splitWavExporting,
    exportSplitWav,
    mp3Available,
    mp3Exporting,
    exportMp3,
    splitMp3Exporting,
    exportSplitMp3,
    videoExport,
    generateFullAudio,
    selectedMeasureRange,
    measureAudioGenerating,
    measurePlaybackMode,
    measureAudioNoteTimings,
    pitchInputPlayback,
    measureAudioElement,
    measureAudioCountIn,
    playScoreInputRange,
    measureSpans,
    selectedSequenceRange,
    sequenceJumpToolbarProps,
    notifySelection,
    playSelectedMeasures,
    playFromCurrentMeasure,
    playAll,
    metronomeEnabled,
    setMetronomeEnabled,
    stopMeasurePlayback,
    highlightedDocuments,
    noteSpans,
    lyricSpans,
    previewInstrument,
    previewPercussion,
    stopPreviewInstrument,
    previewAudioPlaying,
    handleSourceChange,
    handleSelect,
    handleFormatScore,
    handleEditSelection,
    describeSelection,
    importingFile,
    handleImportFile,
    panels,
    setSelectedLineRange,
    handleSectionJump,
    sectionJumpToolbarProps,
    handleNoteRangeSelect,
    handleEditorSelectionChange,
    notePlaybackSelectionActive,
    selectedNoteCells,
    selectedNoteByteRanges,
    handleLyricRangeSelect,
    handleLyricEditorSelectionChange,
    selectedLyricCells,
    handleMeasureRangeSelect,
    handlePlayNoteSelection,
    noPartsSelected,
    staffNotation,
    previewLayout,
  } = useAppController()
  const previewInteractive = wasm.status === 'ready'
  const handleAccountSignOut = useCallback(() => {
    syncedShare.onSignOut()
    if (preference.backend === 'cloud') void switchBackend({ kind: 'local' })
  }, [syncedShare, preference, switchBackend])
  const cloudOnly = (open: () => void) =>
    backend.kind === 'cloud' ? open : undefined
  return (
    <div className="app">
      <AssetLoadingBanner
        soundfontStatus={soundfont.status}
        soundfontLoadedBytes={soundfont.loadedBytes}
        soundfontTotalBytes={soundfont.totalBytes}
        fontsStatus={fonts.status}
        fontsLoadedBytes={fonts.loadedBytes}
        fontsTotalBytes={fonts.totalBytes}
        wasmStatus={wasm.status}
        wasmLoadedBytes={wasm.loadedBytes}
        wasmTotalBytes={wasm.totalBytes}
      />
      <AppHeader
        audioAvailable={audioAvailable}
        soundfontReady={soundfontReady}
        store={store}
        onSelect={handleSelect}
        onCreate={handleCreate}
        onCreateFolder={handleCreateFolder}
        onDuplicate={handleDuplicate}
        onRename={handleRename}
        onDelete={handleDelete}
        onMoveFolder={handleMoveFolder}
        onDeleteFolder={handleDeleteFolder}
        onMoveSelection={handleMoveSelection}
        onDeleteSelection={handleDeleteSelection}
        onOpenStorageSettings={() => panels.setStorageSettingsOpen(true)}
        saveStatus={saveStatus}
        saveLabel={saveLabel}
        autosaveDeadline={autosaveDeadline}
        creatingFile={creatingFile}
        creatingFolder={creatingFolder}
        deletingFileName={deletingFileName}
        duplicatingFile={duplicatingFile}
        renamingFileName={renamingFileName}
        isLoadingCloud={isLoadingCloud}
        fileTextLoading={fileTextLoading}
        cloudLoadFailure={cloudLoadFailure}
        onOpenBin={() => panels.setBinOpen(true)}
        onOpenSyncPanel={cloudOnly(() => panels.setSyncPanelOpen(true))}
        onOpenHistory={cloudOnly(() => panels.setHistoryOpen(true))}
        hasDocuments={documents.length > 0}
        rendering={rendering}
        audioGenerating={audioGenerating}
        wavUrl={wavUrl}
        onGenerateAudio={generateFullAudio}
        pdfAvailable={pdfAvailable}
        pdfFontsReady={pdfFontsReady}
        pdfExporting={pdfExporting}
        onExportPdf={exportPdf}
        splitPdfExporting={splitPdfExporting}
        onExportSplitPdf={exportSplitPdf}
        midiAvailable={midiAvailable}
        midiExporting={midiExporting}
        onExportMidi={exportMidi}
        splitMidiExporting={splitMidiExporting}
        onExportSplitMidi={exportSplitMidi}
        splitWavExporting={splitWavExporting}
        onExportSplitWav={exportSplitWav}
        mp3Available={mp3Available}
        mp3Exporting={mp3Exporting}
        mp3Url={mp3Url}
        onExportMp3={exportMp3}
        splitMp3Exporting={splitMp3Exporting}
        onExportSplitMp3={exportSplitMp3}
        onExportVideo={videoExport.open}
        partsCount={parts.length}
        importing={importingFile}
        onImportFile={handleImportFile}
        onLoadFolderText={loadFolderText}
        syncedShare={syncedShare}
        onSignOut={handleAccountSignOut}
      />
      <VideoExportDialog videoExport={videoExport} />
      <AppOverlays
        fileOpError={fileOpError}
        setFileOpError={setFileOpError}
        storageSettingsOpen={panels.storageSettingsOpen}
        setStorageSettingsOpen={panels.setStorageSettingsOpen}
        backend={backend}
        isLoadingCloud={isLoadingCloud}
        preference={preference}
        switchBackend={switchBackend}
        store={store}
        setStore={setStore}
        refreshSaveStatus={refreshSaveStatus}
        selectedMeasureRange={selectedMeasureRange}
        binOpen={panels.binOpen}
        setBinOpen={panels.setBinOpen}
        syncPanelOpen={panels.syncPanelOpen}
        hasUnsavedEdits={autosaveDeadline !== null}
        setSyncPanelOpen={panels.setSyncPanelOpen}
        historyOpen={panels.historyOpen}
        setHistoryOpen={panels.setHistoryOpen}
        fileId={fileId}
        onRestoreVersion={handleSourceChange}
        onRestore={handleRestore}
        restoringFileName={restoringFileName}
        pendingDownload={pendingDownload}
        onConfirmDownload={confirmPendingDownload}
        onCancelDownload={cancelPendingDownload}
        accountDialog={syncedShare.accountDialog}
        onCloseAccountDialog={syncedShare.onCloseAccountDialog}
        onSignIn={syncedShare.onSignIn}
      />
      <ExportAudioToast
        open={
          audioGenerating ||
          mp3Exporting ||
          splitWavExporting ||
          splitMp3Exporting
        }
        label={
          audioGenerating
            ? 'Generating WAV…'
            : mp3Exporting
              ? 'Generating MP3…'
              : splitWavExporting
                ? 'Exporting WAV (ZIP)…'
                : 'Exporting MP3 (ZIP)…'
        }
      />
      {syncedShareViewerActive &&
      showsSharedViewerNotice(syncedShare.viewerStatus) ? (
        <SharedViewerNotice
          status={syncedShare.viewerStatus}
          traceId={syncedShare.viewerTraceId}
        />
      ) : (
        <AppWorkspace
          scoreControls={
            <>
              <PresetMenu {...presetMenuProps} />
              {sequenceJumpToolbarProps.entries.length > 0 ? (
                <ScoreNavigation
                  kind="Sequence"
                  {...sequenceJumpToolbarProps}
                />
              ) : (
                <ScoreNavigation kind="Sections" {...sectionJumpToolbarProps} />
              )}
              <PartToggles {...partTogglesMenuProps} />
            </>
          }
          editorCollapsed={editorCollapsed}
          setEditorCollapsed={setEditorCollapsed}
          fileSwitchLoading={fileSwitchLoading}
          hideEditor={sharedPreview !== null || syncedShareViewerActive}
          editorRef={editorRef}
          partFocusHandleRef={partFocusHandleRef}
          fileId={fileId}
          source={source}
          handleSourceChange={handleSourceChange}
          handleFormatScore={handleFormatScore}
          handleEditSelection={handleEditSelection}
          describeSelection={describeSelection}
          readOnly={readOnly}
          diagnostics={diagnostics}
          diagnosticViewZones={diagnosticViewZones}
          measureSpans={measureSpans}
          selectedSectionLabels={sectionJumpToolbarProps.highlighted}
          setSelectedLineRange={setSelectedLineRange}
          notifySelection={notifySelection}
          setEditPartsOpen={panels.setEditPartsOpen}
          setEditMetadataOpen={panels.setEditMetadataOpen}
          audioAvailable={audioAvailable}
          selectedSequenceRange={selectedSequenceRange}
          playFromCurrentMeasure={playFromCurrentMeasure}
          playAll={playAll}
          metronomeEnabled={metronomeEnabled}
          onMetronomeEnabledChange={setMetronomeEnabled}
          measurePlaybackMode={measurePlaybackMode}
          stopMeasurePlayback={stopMeasurePlayback}
          selectedMeasureRange={selectedMeasureRange}
          measureAudioGenerating={measureAudioGenerating}
          soundfontReady={soundfontReady}
          playSelectedMeasures={playSelectedMeasures}
          notePlaybackSelectionActive={notePlaybackSelectionActive}
          playNoteSelection={handlePlayNoteSelection}
          editPartsOpen={panels.editPartsOpen}
          partDeclarations={partDeclarations}
          parts={parts}
          handlePartDeclarationChange={panels.handlePartDeclarationChange}
          handleShiftPartOctave={panels.handleShiftPartOctave}
          previewInstrument={previewInstrument}
          previewPercussion={previewPercussion}
          stopPreviewInstrument={stopPreviewInstrument}
          previewAudioPlaying={previewAudioPlaying}
          editMetadataOpen={panels.editMetadataOpen}
          parsedMetadata={panels.parsedMetadata}
          metadataPresetName={panels.metadataPresetName}
          handleMetadataFieldChange={panels.handleMetadataFieldChange}
          // The preview's click/hover resolvers call `poentaroWasm()`
          // synchronously, so its SVG only appears once the main-thread
          // component is instantiated — a click can never land before then.
          documents={previewInteractive ? documents : []}
          highlightedDocuments={previewInteractive ? highlightedDocuments : []}
          rendering={rendering || !previewInteractive}
          handleSectionJump={({ label, sequenceEntryIndex }) => {
            if (sequenceEntryIndex === undefined) handleSectionJump(label)
            else sequenceJumpToolbarProps.onJump(sequenceEntryIndex)
          }}
          handleNoteRangeSelect={handleNoteRangeSelect}
          handleEditorSelectionChange={handleEditorSelectionChange}
          selectedNoteCells={selectedNoteCells}
          selectedNoteByteRanges={selectedNoteByteRanges}
          noteSpans={noteSpans}
          handleLyricRangeSelect={handleLyricRangeSelect}
          handleLyricEditorSelectionChange={handleLyricEditorSelectionChange}
          selectedLyricCells={selectedLyricCells}
          lyricSpans={lyricSpans}
          handleMeasureRangeSelect={handleMeasureRangeSelect}
          audioGenerating={audioGenerating}
          wavUrl={wavUrl}
          wavFilename={wavFilename}
          mp3Exporting={mp3Exporting}
          mp3Url={mp3Url}
          mp3Filename={mp3Filename}
          onRequestAudioDownload={(url, filename) =>
            requestDownload(url, filename, false)
          }
          noteTimings={noteTimings}
          measureAudioNoteTimings={measureAudioNoteTimings}
          pitchInputPlayback={pitchInputPlayback}
          measureAudioElement={measureAudioElement}
          measureAudioCountIn={measureAudioCountIn}
          playScoreInputRange={playScoreInputRange}
          noPartsSelected={noPartsSelected}
          staffNotation={staffNotation}
          previewLayout={previewLayout}
          partToggles={partToggles}
          onPartFocusDraftChange={setPartFocusDraft}
        />
      )}
    </div>
  )
}
