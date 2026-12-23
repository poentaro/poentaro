import type { FileStoreState } from './fileStore'
import { NOT_LOADED } from './fileText'
import type { FileText } from './poentaroWasm'

function mergeAddedRemoved<T>(
  prevRecord: Record<string, T>,
  baseRecord: Record<string, T>,
  nextRecord: Record<string, T>,
  resolveAdded: (key: string) => T,
): Record<string, T> {
  const result = { ...prevRecord }
  for (const key of Object.keys(baseRecord)) {
    if (!(key in nextRecord)) delete result[key]
  }
  for (const key of Object.keys(nextRecord)) {
    if (!(key in baseRecord)) result[key] = resolveAdded(key)
  }
  return result
}

/**
 * Reconciles the result of an async structural operation (create/duplicate/
 * rename/delete/restore) with whatever the store has become since the
 * operation's `base` snapshot was read — instead of blindly replacing state
 * with `next`, which would discard any edits or other operations applied to
 * `prev` while the async call was in flight. Only the keys the operation
 * actually added or removed (relative to `base`) are applied to `prev`;
 * every other key is left exactly as `prev` has it. A file moved by the
 * operation (rename's `from` -> `to`, delete, restore) is recognised by its
 * file id, and the destination takes `prev`'s current text of the source key
 * when still present, so a concurrent edit to the file being
 * renamed/restored isn't lost either.
 */
export function mergeBackendResult(
  prev: FileStoreState,
  base: FileStoreState,
  next: FileStoreState,
): FileStoreState {
  /** `prev`'s text of a file the operation took from where `base` had it. */
  const carriedText = (id: string | undefined): FileText | undefined => {
    if (id === undefined) return undefined
    if (id in base.bin && !(id in next.bin)) return prev.bin[id]?.text
    const source = Object.keys(base.userFiles).find(
      (key) => base.fileIds[key] === id && next.fileIds[key] !== id,
    )
    return source === undefined ? undefined : prev.userFiles[source]
  }

  const foldersChanged =
    JSON.stringify(next.folders ?? []) !== JSON.stringify(base.folders ?? [])
  const folders = foldersChanged ? next.folders : prev.folders
  return {
    ...(folders && folders.length > 0 ? { folders } : {}),
    active: next.active !== base.active ? next.active : prev.active,
    userFiles: mergeAddedRemoved(
      prev.userFiles,
      base.userFiles,
      next.userFiles,
      (key) =>
        carriedText(next.fileIds[key]) ?? next.userFiles[key] ?? NOT_LOADED,
    ),
    bin: mergeAddedRemoved(prev.bin, base.bin, next.bin, (id) => ({
      path: next.bin[id]?.path ?? '',
      text: carriedText(id) ?? next.bin[id]?.text ?? NOT_LOADED,
    })),
    fileIds: mergeAddedRemoved(
      prev.fileIds,
      base.fileIds,
      next.fileIds,
      (key) => next.fileIds[key] ?? '',
    ),
  }
}

/** Every file's text by file id, in use or in the bin. */
function textById(state: FileStoreState): Map<string, FileText> {
  return new Map([
    ...Object.entries(state.userFiles).flatMap(([key, text]) => {
      const id = state.fileIds[key]
      return id === undefined ? [] : [[id, text] as const]
    }),
    ...Object.entries(state.bin).map(([id, { text }]) => [id, text] as const),
  ])
}

/**
 * `prev` with the texts `loaded` has read for files that `prev` still holds
 * as not loaded. A text already in `prev` is never replaced, so an edit made
 * while the read was in flight is kept; files are matched by id.
 */
export function mergeLoadedTexts(
  prev: FileStoreState,
  loaded: FileStoreState,
): FileStoreState {
  const loadedById = textById(loaded)
  const filled = (id: string | undefined, text: FileText): FileText => {
    const carried = id === undefined ? undefined : loadedById.get(id)
    return text.tag === 'not-loaded' && carried?.tag === 'loaded'
      ? carried
      : text
  }
  return {
    ...prev,
    userFiles: Object.fromEntries(
      Object.entries(prev.userFiles).map(([key, text]) => [
        key,
        filled(prev.fileIds[key], text),
      ]),
    ),
    bin: Object.fromEntries(
      Object.entries(prev.bin).map(([id, { path, text }]) => [
        id,
        { path, text: filled(id, text) },
      ]),
    ),
  }
}
