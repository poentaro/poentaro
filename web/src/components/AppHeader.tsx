import { CommitIcon, Link2Icon } from '@radix-ui/react-icons'
import { useLayoutEffect, useRef, useState } from 'react'
import type { FileStoreState } from '../fileStore'
import { sortedBinNames } from '../fileStore'
import type { CloudLoadFailure } from '../hooks/useCloudStoreLoader'
import type { FolderShares } from '../hooks/useFolderShares'
import { MOBILE_BREAKPOINT_QUERY, useMediaQuery } from '../hooks/useMediaQuery'
import type { SelectionExport } from '../hooks/useSelectionExport'
import type { SharedFolderViewer } from '../hooks/useSharedFolderViewer'
import type { DisplaySaveStatus } from '../hooks/useStorageBackend'
import type { SyncedShareViewerStatus } from '../hooks/useSyncedShareViewer'
import type { VideoExport } from '../hooks/useVideoExport'
import type { SelectionMove, SelectionUnit } from '../poentaroWasm'
import type { SharePayload } from '../shareUrl'
import type { SyncedShareFailure } from '../syncedShare/errors'
import { ExportControls } from './ExportControls'
import { FileSwitcher } from './FileSwitcher'
import { ProfileControl } from './ProfileControl'
import { SaveStatusBadge } from './SaveStatusBadge'
import { ShareBanner } from './ShareBanner'
import { SharedFolderSwitcher } from './SharedFolderSwitcher'
import { SyncedShareErrorDialog } from './SyncedShareErrorDialog'
import { TooltipButton } from './ToolbarTooltip'
import { VideoExportDialog } from './VideoExportDialog'
import './AppHeader.css'

declare const __BUILD_COMMIT__: string

export interface SyncedShareHeaderProps {
  sharedPreview: SharePayload | null
  onImportShared: () => void
  onDismissShared: () => void
  /** Non-null while a `#synced=` link is being viewed. Takes a back seat to
   * `sharedPreview` if both are somehow present at once (a documented edge
   * case, not expected in practice). */
  viewerActive: boolean
  /** The shared folder being viewed (static or synced link), if any. */
  sharedFolder: SharedFolderViewer | null
  viewerStatus: SyncedShareViewerStatus
  viewerFilename: string | null
  onImportSyncedShare: () => void
  onDiscardSyncedShare: () => void
  /** Whether the active file can have a live link (cloud files only) --
   * see `useSyncedShareOwner.ts`. */
  canSync: boolean
  isSynced: boolean
  syncedShareLink: string | null
  /** Whether this browser has an account session -- see
   * `useSyncedShareOwner.ts`. */
  isSignedIn: boolean
  /** The signed-in account's email, for the header chip and the "Synced
   * as" identity row; `null` while signed out. */
  accountEmail: string | null
  onStartSync: () => Promise<string | null>
  onStopSync: () => void
  /** Opens the account dialog (`AccountAuthModal`) on its sign-in form. */
  onSignIn: () => void
  /** Opens the change password dialog. */
  onChangePassword: () => void
  /** Opens the dialog that connects an AI agent with an API key. */
  onOpenApiKeys: () => void
  /** Ends this browser's session, stopping any active sync first. */
  onSignOut: () => void
  /** Drives the full-screen error dialog (task 9) -- non-null while a
   * Synced Share request has failed. */
  syncFailure: SyncedShareFailure | null
  onDismissSyncFailure: () => void
  folderShares: FolderShares
}

interface AppHeaderProps {
  audioAvailable?: boolean
  soundfontReady: boolean
  store: FileStoreState
  onSelect: (name: string) => void
  onCreate: (folder: string | undefined, name: string) => void
  onCreateFolder: (
    parent: string | undefined,
    name: string,
  ) => Promise<FileStoreState | undefined>
  onDuplicate: (path: string) => void
  onRename: (from: string, to: string) => void
  onDelete: (name: string) => void
  onMoveFolder: (from: string, to: string) => void
  onDeleteFolder: (folder: string) => void
  onMoveSelection: (moves: SelectionMove[]) => void
  onDeleteSelection: (units: SelectionUnit[]) => void
  onOpenStorageSettings: () => void
  saveStatus: DisplaySaveStatus
  saveLabel: string | null
  autosaveDeadline: number | null
  creatingFile?: boolean
  creatingFolder?: boolean
  deletingFileName?: string | null
  duplicatingFile?: boolean
  renamingFileName?: string | null
  isLoadingCloud: boolean
  fileTextLoading: boolean
  cloudLoadFailure?: CloudLoadFailure | null
  onOpenBin: () => void
  onOpenSyncPanel?: () => void
  onOpenHistory?: () => void
  hasDocuments: boolean
  rendering: boolean
  audioGenerating?: boolean
  wavUrl?: string | null
  onGenerateAudio?: () => void
  pdfAvailable?: boolean
  pdfFontsReady?: boolean
  pdfExporting?: boolean
  onExportPdf?: () => void
  splitPdfExporting?: boolean
  onExportSplitPdf?: () => void
  midiAvailable?: boolean
  midiExporting?: boolean
  onExportMidi?: () => void
  splitMidiExporting?: boolean
  onExportSplitMidi?: () => void
  splitWavExporting?: boolean
  onExportSplitWav?: () => void
  mp3Available?: boolean
  mp3Exporting?: boolean
  mp3Url?: string | null
  onExportMp3?: () => void
  splitMp3Exporting?: boolean
  onExportSplitMp3?: () => void
  /** Exports the whole score, or the selection, as a video. */
  videoExport?: VideoExport
  selectionExport?: SelectionExport
  partsCount?: number
  importing?: boolean
  onImportFile?: (file: File, folder?: string) => void
  onLoadFolderText?: (folder: string) => Promise<void>
  syncedShare: SyncedShareHeaderProps
  /** The header account chip's only action -- see `App.tsx`'s
   * `handleAccountSignOut`. Everything else `ProfileControl` needs comes
   * off `syncedShare`. */
  onSignOut: () => void
}

function fitHeader(header: HTMLElement, mobile: boolean) {
  if (mobile) {
    header.setAttribute('data-compact', '')
    return
  }
  header.removeAttribute('data-compact')
  header.toggleAttribute(
    'data-compact',
    header.scrollWidth > header.clientWidth,
  )
}

export function AppHeader({
  audioAvailable,
  soundfontReady,
  store,
  onSelect,
  onCreate,
  onCreateFolder,
  onDuplicate,
  onRename,
  onDelete,
  onMoveFolder,
  onDeleteFolder,
  onMoveSelection,
  onDeleteSelection,
  onOpenStorageSettings,
  saveStatus,
  saveLabel,
  autosaveDeadline,
  creatingFile,
  creatingFolder,
  deletingFileName,
  duplicatingFile,
  renamingFileName,
  isLoadingCloud,
  fileTextLoading,
  cloudLoadFailure,
  onOpenBin,
  onOpenSyncPanel,
  onOpenHistory,
  hasDocuments,
  rendering,
  audioGenerating,
  wavUrl,
  onGenerateAudio,
  pdfAvailable,
  pdfFontsReady,
  pdfExporting,
  onExportPdf,
  splitPdfExporting,
  onExportSplitPdf,
  midiAvailable,
  midiExporting,
  onExportMidi,
  splitMidiExporting,
  onExportSplitMidi,
  splitWavExporting,
  onExportSplitWav,
  mp3Available,
  mp3Exporting,
  mp3Url,
  onExportMp3,
  splitMp3Exporting,
  onExportSplitMp3,
  videoExport,
  selectionExport,
  partsCount,
  importing,
  onImportFile,
  onLoadFolderText,
  syncedShare,
  onSignOut,
}: AppHeaderProps) {
  const [shareModalOpen, setShareModalOpen] = useState(false)
  const headerRef = useRef<HTMLElement>(null)
  const mobile = useMediaQuery(MOBILE_BREAKPOINT_QUERY)
  useLayoutEffect(() => {
    if (headerRef.current) fitHeader(headerRef.current, mobile)
  })
  useLayoutEffect(() => {
    const header = headerRef.current
    if (!header) return
    const observer = new ResizeObserver(() => fitHeader(header, mobile))
    observer.observe(header)
    return () => observer.disconnect()
  }, [mobile])

  const {
    sharedPreview,
    sharedFolder,
    viewerActive: syncedShareViewerActive,
  } = syncedShare
  const showOwnedFileControls = !sharedPreview && !syncedShareViewerActive
  return (
    <header
      ref={headerRef}
      className="app-header"
      data-shared-folder={sharedFolder ? '' : undefined}
    >
      <div className="app-header-file">
        {sharedFolder && <SharedFolderSwitcher viewer={sharedFolder} />}
        {showOwnedFileControls && (
          <FileSwitcher
            store={store}
            triggerLabel={store.active}
            shareModalOpen={shareModalOpen}
            onShareModalOpenChange={setShareModalOpen}
            onSelect={onSelect}
            onCreate={onCreate}
            onCreateFolder={onCreateFolder}
            onDuplicate={onDuplicate}
            onRename={onRename}
            onDelete={onDelete}
            onMoveFolder={onMoveFolder}
            onDeleteFolder={onDeleteFolder}
            onMoveSelection={onMoveSelection}
            onDeleteSelection={onDeleteSelection}
            onOpenStorageSettings={onOpenStorageSettings}
            creating={creatingFile}
            creatingFolder={creatingFolder}
            deletingName={deletingFileName}
            duplicating={duplicatingFile}
            renamingName={renamingFileName}
            isLoadingCloud={isLoadingCloud}
            fileTextLoading={fileTextLoading}
            cloudLoadFailure={cloudLoadFailure}
            importing={importing}
            onImportFile={onImportFile}
            onLoadFolderText={onLoadFolderText}
            binNames={sortedBinNames(store)}
            onOpenBin={onOpenBin}
            onOpenHistory={onOpenHistory}
            canSync={syncedShare.canSync}
            isSynced={syncedShare.isSynced}
            syncedShareLink={syncedShare.syncedShareLink}
            isSignedIn={syncedShare.isSignedIn}
            accountEmail={syncedShare.accountEmail}
            onStartSync={syncedShare.onStartSync}
            onStopSync={syncedShare.onStopSync}
            onSignIn={syncedShare.onSignIn}
            folderShares={syncedShare.folderShares}
          />
        )}
      </div>
      <ShareBanner syncedShare={syncedShare} importDisabled={isLoadingCloud} />
      <div className="app-header-actions">
        <SyncedShareErrorDialog
          failure={syncedShare.syncFailure}
          onDismiss={syncedShare.onDismissSyncFailure}
        />
        {showOwnedFileControls && (
          <TooltipButton
            type="button"
            className="preview-export-btn"
            aria-label="Share"
            aria-haspopup="dialog"
            tooltip="Share"
            onClick={() => setShareModalOpen(true)}
          >
            <Link2Icon aria-hidden="true" />
            <span className="header-action-label">Share</span>
          </TooltipButton>
        )}
        <ExportControls
          hasDocuments={hasDocuments}
          rendering={rendering}
          audioGenerating={audioGenerating}
          wavUrl={wavUrl}
          soundfontReady={soundfontReady}
          onGenerateAudio={onGenerateAudio}
          pdfAvailable={pdfAvailable}
          pdfFontsReady={pdfFontsReady}
          pdfExporting={pdfExporting}
          onExportPdf={onExportPdf}
          splitPdfExporting={splitPdfExporting}
          onExportSplitPdf={onExportSplitPdf}
          midiAvailable={midiAvailable}
          midiExporting={midiExporting}
          onExportMidi={onExportMidi}
          splitMidiExporting={splitMidiExporting}
          onExportSplitMidi={onExportSplitMidi}
          audioAvailable={audioAvailable}
          splitWavExporting={splitWavExporting}
          onExportSplitWav={onExportSplitWav}
          mp3Available={mp3Available}
          mp3Exporting={mp3Exporting}
          mp3Url={mp3Url}
          onExportMp3={onExportMp3}
          splitMp3Exporting={splitMp3Exporting}
          onExportSplitMp3={onExportSplitMp3}
          onExportVideo={videoExport?.open}
          selectionExport={selectionExport}
          partsCount={partsCount}
          isLoadingCloud={isLoadingCloud || fileTextLoading}
        />
        {showOwnedFileControls && (
          <SaveStatusBadge
            status={saveStatus}
            label={saveLabel}
            onOpen={onOpenSyncPanel}
            autosaveDeadline={autosaveDeadline}
          />
        )}
      </div>
      <div className="app-header-profile">
        <a
          className={mobile ? 'preview-export-btn' : 'app-header-commit'}
          href={`https://github.com/poentaro/poentaro/commit/${__BUILD_COMMIT__}`}
          aria-label={`View deployed commit ${__BUILD_COMMIT__.slice(0, 7)} on GitHub`}
          title={__BUILD_COMMIT__}
          target="_blank"
          rel="noopener noreferrer"
        >
          {mobile ? (
            <CommitIcon aria-hidden="true" />
          ) : (
            __BUILD_COMMIT__.slice(0, 7)
          )}
        </a>
        <ProfileControl
          isSignedIn={syncedShare.isSignedIn}
          accountEmail={syncedShare.accountEmail}
          isSynced={syncedShare.isSynced}
          onSignIn={syncedShare.onSignIn}
          onChangePassword={syncedShare.onChangePassword}
          onOpenApiKeys={syncedShare.onOpenApiKeys}
          onSignOut={onSignOut}
        />
      </div>
      {videoExport && <VideoExportDialog videoExport={videoExport} />}
    </header>
  )
}
