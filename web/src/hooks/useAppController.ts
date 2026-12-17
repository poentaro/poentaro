import { useCallback, useEffect, useRef, useState } from 'react'
import { fileIdForName } from '../fileStore'
import type { EditorHandle } from '../types'
import { staffClefFor } from '../worker/staffClef'
import { useAppPanels } from './useAppPanels'
import { useAppSelectionAndNavigation } from './useAppSelectionAndNavigation'
import { useAssetLoader } from './useAssetLoader'
import { useChosenPreset } from './useChosenPreset'
import { useDocumentTitle } from './useDocumentTitle'
import { useFileImport } from './useFileImport'
import { useFileOperations } from './useFileOperations'
import { useFontsLoader } from './useFontsLoader'
import { useKeyboardShortcuts } from './useKeyboardShortcuts'
import type { PreviewSelectionPlayback } from './useMeasureRangeSelection'
import { useOpenFile } from './useOpenFile'
import { usePartFocusSelectionRouting } from './usePartFocusSelectionRouting'
import { usePartTogglePruning } from './usePartTogglePruning'
import { usePartToggles } from './usePartToggles'
import { usePoentaroWorker } from './usePoentaroWorker'
import { usePresetMenu } from './usePresetMenu'
import { useScoreFormatting } from './useScoreFormatting'
import { useScoreSource } from './useScoreSource'
import type { SelectedSequenceRange } from './useSequenceNavigation'
import { useStorageBackend } from './useStorageBackend'
import { useUrlFileSync } from './useUrlFileSync'
import { useWasmLoader } from './useWasmLoader'
import { noPartsSelected as computeNoPartsSelected } from './workerHelpers'

/** Wires every hook `App` needs into the one flat object its JSX renders
 * from. Split out of `App` to keep it under the line-count cap. */
export function useAppController() {
  const storage = useStorageBackend()
  const {
    store,
    setStore,
    backend,
    isLoadingCloud,
    cloudLoadFailure,
    saveStatus,
    saveLabel,
    autosaveDeadline,
    preference,
    switchBackend,
    flushPendingSave,
    refreshSaveStatus,
  } = storage
  const [editorCollapsed, setEditorCollapsed] = useState(false)

  const {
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
  } = useFileOperations(store, setStore, backend)
  const {
    openFile,
    opening,
    openedOnDemand,
    setOpenedOnDemand,
    loadFolderText,
  } = useOpenFile(store, setStore, backend, setFileOpError)
  useUrlFileSync(store, openFile, isLoadingCloud)
  const {
    sharedPreview,
    sharedFolder,
    syncedShareViewerActive,
    source,
    readOnly: sourceReadOnly,
    textLoading,
    syncedShare,
  } = useScoreSource(
    store,
    backend,
    setStore,
    setFileOpError,
    setEditorCollapsed,
    saveStatus,
  )
  // Typing into the open file while another one is being read would race it.
  const readOnly = sourceReadOnly || opening
  const fileId = sharedFolder?.fileId ?? fileIdForName(store, store.active)
  useDocumentTitle(store.active)
  const editorRef = useRef<EditorHandle>(null)
  const { partFocusHandleRef, selectionEditorRef } =
    usePartFocusSelectionRouting(editorRef)
  const selectedSequenceRangeRef = useRef<SelectedSequenceRange | null>(null)
  const previewSelectionPlaybackRef = useRef<PreviewSelectionPlayback>({})
  const soundfont = useAssetLoader('/fonts/GeneralUser_GS.sf2')
  const fonts = useFontsLoader()
  const wasm = useWasmLoader()
  const soundfontReady = soundfont.status === 'ready'
  const pdfFontsReady = fonts.status === 'ready'

  // The part focus editor's last good draft. While it is set, everything
  // that reads the score (preview, spans, playback, pitch description)
  // follows it instead of the untouched `source`.
  const [partFocusDraft, setPartFocusDraft] = useState<string | null>(null)

  const {
    partToggles,
    setDisabledParts,
    setSoloedParts,
    handlePartToggle,
    handleSoloToggle,
  } = usePartToggles(fileId)
  const { chosenPreset, setChosenPreset } = useChosenPreset(
    fileId,
    source,
    wasm.status === 'ready',
  )

  // Bulk part edits in a read-only score apply to a local copy of its presets.
  const [localPartPreset, setLocalPartPreset] = useState<{
    fileId: string
    source: string
    editedSource: string
  } | null>(null)
  const localPresetSource =
    readOnly &&
    localPartPreset?.fileId === fileId &&
    localPartPreset.source === source
      ? localPartPreset.editedSource
      : undefined

  const {
    parts,
    visibility,
    sectionRanges,
    sequenceEntries,
    playNoteSelection,
    updatePartDeclaration,
    formatScore,
    shiftPartOctave,
    editRange,
    importFromFile,
    staffNotation,
    notifySelection,
    measureSpans,
    noteSpans,
    lyricSpans,
    measurePlaybackMode,
    measureAudioGenerating,
    selectedMeasureRange,
    playSelectedMeasures,
    playFromCurrentMeasure,
    stopMeasurePlayback,
    ...workerResults
  } = usePoentaroWorker(
    partFocusDraft ?? localPresetSource ?? source,
    partToggles,
    chosenPreset,
    wasm.status === 'ready',
    store.active,
    soundfont.bytes,
    fonts.fonts,
    selectedSequenceRangeRef,
    previewSelectionPlaybackRef,
  )
  const previewRendering =
    wasm.status === 'loading' ||
    (wasm.status === 'ready' &&
      (staffClefFor(staffNotation.notation) !== undefined
        ? staffNotation.loading
        : workerResults.rendering))
  const waitingForPreview = openedOnDemand === store.active && previewRendering
  const fileSwitchLoading =
    !sharedPreview && !syncedShareViewerActive && (opening || waitingForPreview)
  useEffect(() => {
    if (openedOnDemand !== null && !waitingForPreview) setOpenedOnDemand(null)
  }, [openedOnDemand, waitingForPreview, setOpenedOnDemand])
  usePartTogglePruning(parts, setDisabledParts, setSoloedParts)

  const handleSourceChange = useCallback(
    (value: string) => {
      setStore((prev) => backend.updateActiveContent(prev, value))
    },
    [setStore, backend],
  )
  const handlePartPresetChange = useCallback(
    (editedSource: string) => {
      if (readOnly) setLocalPartPreset({ fileId, source, editedSource })
      else handleSourceChange(editedSource)
    },
    [fileId, source, readOnly, handleSourceChange],
  )
  const handleSelect = useCallback(
    (name: string) => {
      flushPendingSave()
      void openFile(name)
    },
    [openFile, flushPendingSave],
  )
  const { handleFormatScore, handleKeyboardSave } = useScoreFormatting(
    storage,
    { source, readOnly, formatScore },
  )
  const { importingFile, handleImportFile } = useFileImport(
    store,
    backend,
    setStore,
    setFileOpError,
    importFromFile,
  )
  const {
    handlePartPillToggle,
    handleSoloPillToggle,
    handleAllPartsToggle,
    handleAllSoloToggle,
    presetMenuProps,
    staffNotation: presetStaffNotation,
  } = usePresetMenu({
    source: localPresetSource ?? source,
    readOnly,
    wasmReady: wasm.status === 'ready',
    parts,
    visibility,
    staffNotation,
    setChosenPreset,
    handlePartToggle,
    handleSoloToggle,
    handleSourceChange,
    handlePartPresetChange,
    hasLocalPartPreset: localPresetSource !== undefined,
    setDisabledParts,
    setSoloedParts,
  })
  const panels = useAppPanels(
    source,
    updatePartDeclaration,
    shiftPartOctave,
    handleSourceChange,
    visibility.presetName ?? null,
  )

  const {
    setSelectedLineRange,
    handleSectionJump,
    sectionJumpToolbarProps,
    selectedSequenceRange,
    sequenceJumpToolbarProps,
    handleNoteRangeSelect,
    handleEditorSelectionChange,
    selectedNoteRangePlaybackInfo,
    selectedNoteCells,
    selectedNoteByteRanges,
    handleLyricRangeSelect,
    handleLyricEditorSelectionChange,
    selectedLyricCells,
    handleMeasureRangeSelect,
    handlePlayNoteSelection,
    handleEditSelection,
  } = useAppSelectionAndNavigation(
    sectionRanges,
    selectionEditorRef,
    notifySelection,
    sequenceEntries,
    measureSpans,
    selectedSequenceRangeRef,
    noteSpans,
    lyricSpans,
    playNoteSelection,
    editRange,
    handleSourceChange,
    previewSelectionPlaybackRef,
  )

  const notePlaybackSelectionActive =
    selectedMeasureRange?.sequenceSelection === undefined &&
    selectedNoteRangePlaybackInfo !== null

  useKeyboardShortcuts({
    measureAudioPlaying: measurePlaybackMode !== null,
    measureAudioGenerating,
    soundfontReady,
    selectedMeasureRange,
    selectedSequenceRange,
    playSelectedMeasures,
    playFromCurrentMeasure,
    notePlaybackSelectionActive,
    playNoteSelection: handlePlayNoteSelection,
    stopMeasurePlayback,
    forceSave: handleKeyboardSave,
  })

  const noPartsSelected = computeNoPartsSelected(parts, visibility)
  return {
    ...workerResults,
    staffNotation: presetStaffNotation,
    notifySelection,
    measureSpans,
    noteSpans,
    lyricSpans,
    measurePlaybackMode,
    measureAudioGenerating,
    selectedMeasureRange,
    playSelectedMeasures,
    playFromCurrentMeasure,
    stopMeasurePlayback,
    store,
    setStore,
    backend,
    isLoadingCloud,
    cloudLoadFailure,
    saveStatus,
    saveLabel,
    autosaveDeadline,
    preference,
    switchBackend,
    refreshSaveStatus,
    editorCollapsed,
    setEditorCollapsed,
    setPartFocusDraft,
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
    fileTextLoading: textLoading || opening,
    fileSwitchLoading,
    loadFolderText,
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
    partTogglesMenuProps: {
      parts,
      hiddenParts: new Set(visibility.hiddenParts),
      soloedParts: new Set(visibility.soloedParts),
      onPartToggle: handlePartPillToggle,
      onSoloToggle: handleSoloPillToggle,
      onAllPartsToggle: handleAllPartsToggle,
      onAllSoloToggle: handleAllSoloToggle,
    },
    presetMenuProps,
    parts,
    selectedSequenceRange,
    sequenceJumpToolbarProps,
    handleSourceChange,
    handleSelect,
    handleFormatScore,
    handleEditSelection,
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
  }
}
