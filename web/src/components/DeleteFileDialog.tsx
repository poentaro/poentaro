import { DangerConfirmDialog } from './DangerConfirmDialog'

export interface DeleteFileDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Full path of the file to delete. */
  file: string
  onConfirm: (file: string) => void
}

/** Asks before a file moves to the bin. */
export function DeleteFileDialog({
  open,
  onOpenChange,
  file,
  onConfirm,
}: DeleteFileDialogProps) {
  return (
    <DangerConfirmDialog
      open={open}
      onOpenChange={onOpenChange}
      title={`Delete file "${file}"?`}
      message="The file moves to the bin, where you can restore it."
      confirmLabel="Move to bin"
      onConfirm={() => onConfirm(file)}
    />
  )
}
