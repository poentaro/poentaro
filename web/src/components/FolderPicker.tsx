import type { CSSProperties } from 'react'
import type { MoveTarget } from '../poentaroWasm'
import './FileDialogs.css'

interface FolderPickerProps {
  label: string
  targets: MoveTarget[]
  selected: string
  currentPath?: string
  onSelect: (path: string) => void
}

export function FolderPicker({
  label,
  targets,
  selected,
  currentPath,
  onSelect,
}: FolderPickerProps) {
  return (
    <fieldset className="folder-picker">
      <legend>{label}</legend>
      <div className="move-targets">
        {targets.map((folder) => (
          <button
            key={folder.path}
            type="button"
            aria-pressed={selected === folder.path}
            className="move-target"
            style={{ '--move-depth': folder.depth } as CSSProperties}
            onClick={() => onSelect(folder.path)}
          >
            <span className="move-target-name">{folder.name}</span>
            {folder.path === currentPath ? (
              <span className="move-target-current">current</span>
            ) : null}
          </button>
        ))}
      </div>
    </fieldset>
  )
}
