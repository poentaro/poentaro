import * as Dialog from '@radix-ui/react-dialog'
import { useCallback, useEffect, useId, useRef, useState } from 'react'
import { moveDestination } from '../fileStoreQueries'
import { useWasmReady } from '../hooks/useWasmReady'
import type { MoveTarget } from '../poentaroWasm'
import { FolderPicker } from './FolderPicker'
import './FileDialogs.css'

export interface NewEntryDialogProps {
  /** What is being named: a new file or a new folder. */
  kind: 'file' | 'folder'
  open: boolean
  onOpenChange: (open: boolean) => void
  /** The folder the new entry goes inside; `undefined` for the top level. */
  parent: string | undefined
  onCreate: (parent: string | undefined, name: string) => void
  /** Folder choices and validation for the New file destination. */
  folderPicker?: {
    targets: () => MoveTarget[]
    createFolderError: (
      parent: string | undefined,
      name: string,
    ) => string | undefined
  }
  /** Rust's reason creating this entry would be rejected, if it would. */
  createError: (parent: string | undefined, name: string) => string | undefined
}

/** Asks for the new file's or folder's name; nothing is created until it is
 * confirmed.
 * Rust explains live why a name is rejected. */
export function NewEntryDialog({
  kind,
  open,
  onOpenChange,
  parent,
  onCreate,
  folderPicker,
  createError,
}: NewEntryDialogProps) {
  const isFile = kind === 'file'
  const [draft, setDraft] = useState('')
  const [selected, setSelected] = useState<string>()
  const [newFolder, setNewFolder] = useState<string>()
  const focusNewFolder = useCallback((input: HTMLInputElement | null) => {
    input?.focus()
  }, [])
  const errorId = useId()
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    if (!open) {
      setDraft('')
      setSelected(undefined)
      setNewFolder(undefined)
    }
  }, [open])

  const folder = (selected ?? parent) || undefined
  const trimmed = draft.trim()
  const folderName = newFolder?.trim()
  const wasmReady = useWasmReady()
  const folderError =
    open && wasmReady && folderName
      ? folderPicker?.createFolderError(folder, folderName)
      : undefined
  // The file path creates the folder and the score in one operation.
  const destination =
    open && wasmReady && folderName && !folderError
      ? moveDestination(folderName, folder)
      : folder
  const error =
    folderError ??
    (open && trimmed && wasmReady
      ? createError(destination, trimmed)
      : undefined)
  const canConfirm =
    trimmed !== '' && folderName !== '' && wasmReady && error === undefined

  const confirm = () => {
    if (!canConfirm) return
    onOpenChange(false)
    onCreate(destination, trimmed)
  }

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="file-dialog-overlay" />
        <Dialog.Content
          className="file-dialog"
          aria-describedby={undefined}
          onOpenAutoFocus={(event) => {
            event.preventDefault()
            inputRef.current?.focus()
          }}
        >
          <div className="file-dialog-header">
            <Dialog.Title className="file-dialog-title">
              {kind === 'file' ? 'New file' : 'New folder'}
            </Dialog.Title>
            <Dialog.Close className="file-dialog-close" aria-label="Close">
              ×
            </Dialog.Close>
          </div>
          <form
            className="file-dialog-form"
            onSubmit={(event) => {
              event.preventDefault()
              confirm()
            }}
          >
            <div className="file-dialog-body">
              {!isFile && (
                <p className="file-dialog-hint">
                  {parent === undefined
                    ? 'Name the new folder.'
                    : `Name the new folder inside ${parent}.`}
                </p>
              )}
              <label className="file-dialog-field">
                {isFile ? 'File name' : 'Folder name'}
                <input
                  ref={inputRef}
                  type="text"
                  className="file-dialog-input"
                  aria-describedby={error ? errorId : undefined}
                  aria-invalid={!isFile && error !== undefined}
                  value={draft}
                  onChange={(event) => setDraft(event.target.value)}
                />
              </label>
              {folderPicker && wasmReady && (
                <>
                  <FolderPicker
                    label="Destination folder"
                    targets={folderPicker.targets()}
                    selected={folder ?? ''}
                    onSelect={setSelected}
                  />
                  {newFolder === undefined ? (
                    <button
                      type="button"
                      className="file-dialog-button file-dialog-secondary-action"
                      onClick={() => setNewFolder('')}
                    >
                      New folder here
                    </button>
                  ) : (
                    <div className="file-dialog-folder-draft">
                      <label className="file-dialog-field">
                        New folder name
                        <input
                          ref={focusNewFolder}
                          type="text"
                          className="file-dialog-input"
                          aria-describedby={folderError ? errorId : undefined}
                          aria-invalid={folderError !== undefined}
                          value={newFolder}
                          onChange={(event) => setNewFolder(event.target.value)}
                        />
                      </label>
                      <button
                        type="button"
                        className="file-dialog-button"
                        onClick={() => setNewFolder(undefined)}
                      >
                        Cancel new folder
                      </button>
                    </div>
                  )}
                </>
              )}
              {error ? (
                <p id={errorId} className="file-dialog-warn" role="alert">
                  {error}
                </p>
              ) : null}
            </div>
            <div className="file-dialog-footer">
              <button
                type="button"
                className="file-dialog-button"
                onClick={() => onOpenChange(false)}
              >
                Cancel
              </button>
              <button
                type="submit"
                className="file-dialog-button file-dialog-button--primary"
                disabled={!canConfirm}
              >
                Create
              </button>
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
