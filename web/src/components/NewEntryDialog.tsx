import * as Dialog from '@radix-ui/react-dialog'
import { useEffect, useId, useRef, useState } from 'react'
import { useWasmReady } from '../hooks/useWasmReady'
import './FileDialogs.css'

export interface NewEntryDialogProps {
  /** What is being named: a new file or a new folder. */
  kind: 'file' | 'folder'
  open: boolean
  onOpenChange: (open: boolean) => void
  /** The folder the new entry goes inside; `undefined` for the top level. */
  parent: string | undefined
  onCreate: (parent: string | undefined, name: string) => void
  /** Rust's reason creating this folder would be rejected, if it would. */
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
  createError,
}: NewEntryDialogProps) {
  const isFile = kind === 'file'
  const [draft, setDraft] = useState('')
  const [folderDraft, setFolderDraft] = useState<string>()
  const errorId = useId()
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    if (!open) {
      setDraft('')
      setFolderDraft(undefined)
    }
  }, [open])

  const destination = (isFile ? (folderDraft ?? parent) : parent) || undefined
  const trimmed = draft.trim()
  // The name is checked in Rust, so it can't be confirmed before the wasm
  // component is ready.
  const wasmReady = useWasmReady()
  const error =
    open && trimmed && wasmReady ? createError(destination, trimmed) : undefined
  const canConfirm = trimmed !== '' && wasmReady && error === undefined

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
              {isFile && (
                <>
                  <label className="file-dialog-field">
                    Destination folder
                    <input
                      type="text"
                      className="file-dialog-input"
                      aria-describedby={error ? errorId : undefined}
                      placeholder="Top level"
                      value={destination ?? ''}
                      onChange={(event) => setFolderDraft(event.target.value)}
                    />
                  </label>
                  <p className="file-dialog-hint">
                    Enter an existing or new folder path, or leave blank for the
                    top level.
                  </p>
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
