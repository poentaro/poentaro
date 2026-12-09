import {
  ArchiveIcon,
  CopyIcon,
  CounterClockwiseClockIcon,
  DotsHorizontalIcon,
  FilePlusIcon,
  GearIcon,
  Link2Icon,
  MoveIcon,
  Pencil1Icon,
  PlusIcon,
  TrashIcon,
} from '@radix-ui/react-icons'
import { useState } from 'react'
import { isReadOnlyFile } from '../fileStore'
import { DeleteFileDialog } from './DeleteFileDialog'
import { ImportButton } from './ImportButton'
import { ResponsiveMenu } from './ResponsiveMenu'
import { SpinnerLabel } from './SpinnerLabel'
import { TooltipButton } from './ToolbarTooltip'

export interface FileActionsMenuProps {
  /** Full path of the file the menu acts on. */
  path: string
  duplicating: boolean
  renamingName: string | null
  deletingName: string | null
  onDuplicate: () => void
  onRename: () => void
  onMove: () => void
  onShare?: () => void
  onDelete: (name: string) => void
  /** Absent outside cloud storage, which keeps no history. */
  onOpenHistory?: () => void
  rowName?: string
  toolbar?: {
    folderPath: string | undefined
    creating: boolean
    creatingFolder: boolean
    importing: boolean
    isLoadingCloud: boolean
    binNames: string[]
    onImportFile?: (file: File) => void
    onNewFile: (folder: string | undefined) => void
    onNewFolder: (folder: string | undefined) => void
    onOpenBin: () => void
    onOpenStorageSettings: () => void
  }
}

/** File actions shared by the editor toolbar and the file picker. */
export function FileActionsMenu({
  path,
  duplicating,
  renamingName,
  deletingName,
  onDuplicate,
  onRename,
  onMove,
  onShare,
  onDelete,
  onOpenHistory,
  rowName,
  toolbar,
}: FileActionsMenuProps) {
  const [actionsOpen, setActionsOpen] = useState(false)
  const [confirmingDelete, setConfirmingDelete] = useState(false)
  return (
    <div className={toolbar ? 'export-menu' : 'file-row-actions'}>
      <ResponsiveMenu.Root open={actionsOpen} onOpenChange={setActionsOpen}>
        <ResponsiveMenu.Trigger asChild>
          <TooltipButton
            type="button"
            className={
              rowName === undefined
                ? 'preview-export-btn'
                : 'folder-row-menu-trigger file-row-menu-trigger'
            }
            tooltip={rowName === undefined ? 'File actions' : undefined}
            aria-label={
              rowName === undefined
                ? 'File actions'
                : `Actions for file ${rowName}`
            }
          >
            <DotsHorizontalIcon aria-hidden="true" />
          </TooltipButton>
        </ResponsiveMenu.Trigger>
        <ResponsiveMenu.Content
          className="export-menu-list"
          align="end"
          sideOffset={4}
          title={rowName ?? 'File actions'}
        >
          {toolbar ? (
            <>
              <ResponsiveMenu.Item
                className="export-menu-item"
                disabled={toolbar.creating}
                onSelect={() => toolbar.onNewFile(toolbar.folderPath)}
              >
                <PlusIcon aria-hidden="true" />
                <SpinnerLabel pending={toolbar.creating} label="New" />
              </ResponsiveMenu.Item>
              <ResponsiveMenu.Item
                className="export-menu-item"
                disabled={toolbar.creatingFolder}
                onSelect={() => toolbar.onNewFolder(toolbar.folderPath)}
              >
                <FilePlusIcon aria-hidden="true" />
                <SpinnerLabel
                  pending={toolbar.creatingFolder}
                  label="New folder"
                />
              </ResponsiveMenu.Item>
            </>
          ) : null}
          {toolbar ? (
            <button
              type="button"
              role="menuitem"
              className="export-menu-item"
              disabled={duplicating}
              onClick={async () => {
                await onDuplicate()
                setActionsOpen(false)
              }}
            >
              <CopyIcon aria-hidden="true" />
              <SpinnerLabel pending={duplicating} label="Duplicate" />
            </button>
          ) : (
            <ResponsiveMenu.Item
              className="export-menu-item"
              disabled={duplicating}
              onSelect={onDuplicate}
            >
              <CopyIcon aria-hidden="true" />
              <SpinnerLabel pending={duplicating} label="Duplicate" />
            </ResponsiveMenu.Item>
          )}
          <ResponsiveMenu.Item
            className="export-menu-item"
            disabled={isReadOnlyFile(path) || renamingName === path}
            onSelect={onRename}
          >
            <Pencil1Icon aria-hidden="true" />
            <SpinnerLabel pending={renamingName === path} label="Rename" />
          </ResponsiveMenu.Item>
          <ResponsiveMenu.Item
            className="export-menu-item"
            disabled={isReadOnlyFile(path)}
            onSelect={onMove}
          >
            <MoveIcon aria-hidden="true" />
            Move to…
          </ResponsiveMenu.Item>
          {onShare ? (
            <ResponsiveMenu.Item
              className="export-menu-item"
              data-testid="share-button"
              onSelect={onShare}
            >
              <Link2Icon aria-hidden="true" />
              Share
            </ResponsiveMenu.Item>
          ) : null}
          {onOpenHistory ? (
            <ResponsiveMenu.Item
              className="export-menu-item"
              aria-haspopup="dialog"
              disabled={isReadOnlyFile(path)}
              onSelect={onOpenHistory}
            >
              <CounterClockwiseClockIcon aria-hidden="true" />
              History
            </ResponsiveMenu.Item>
          ) : null}
          {toolbar?.onImportFile ? (
            <ImportButton
              disabled={toolbar.isLoadingCloud}
              importing={toolbar.importing}
              onImportFile={(file) => {
                toolbar.onImportFile?.(file)
                setActionsOpen(false)
              }}
            />
          ) : null}
          <ResponsiveMenu.Item
            className="export-menu-item export-menu-item--danger"
            disabled={isReadOnlyFile(path) || deletingName === path}
            onSelect={() => setConfirmingDelete(true)}
          >
            <TrashIcon aria-hidden="true" />
            <SpinnerLabel pending={deletingName === path} label="Delete" />
          </ResponsiveMenu.Item>
          {toolbar && toolbar.binNames.length > 0 ? (
            <ResponsiveMenu.Item
              className="export-menu-item file-tab-bar-bin-trigger"
              aria-haspopup="dialog"
              onSelect={toolbar.onOpenBin}
            >
              <ArchiveIcon aria-hidden="true" />
              {`Bin (${toolbar.binNames.length})`}
            </ResponsiveMenu.Item>
          ) : null}
          {toolbar ? (
            <ResponsiveMenu.Item
              className="export-menu-item"
              onSelect={toolbar.onOpenStorageSettings}
            >
              <GearIcon aria-hidden="true" />
              Storage…
            </ResponsiveMenu.Item>
          ) : null}
        </ResponsiveMenu.Content>
      </ResponsiveMenu.Root>
      <DeleteFileDialog
        open={confirmingDelete}
        onOpenChange={setConfirmingDelete}
        file={path}
        onConfirm={onDelete}
      />
    </div>
  )
}
