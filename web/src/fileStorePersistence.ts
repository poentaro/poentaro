import { DEMO_FILE_NAMES } from './defaultSource'
import {
  type BinnedFile,
  DEFAULT_FILE_STORE,
  FILE_STORE_KEY,
  type FileStoreState,
  generateFileId,
  loadedFiles,
  loadedFileText,
  STORAGE_KEY,
} from './fileStore'

/** What localStorage holds: file text as plain strings, the shape this key
 * has always had. Local files are always loaded, so the in-memory
 * `FileText` is converted at this boundary only. */
interface StoredBinnedFile {
  path: string
  content: string
}

/** A bin as saved before binned files stopped holding their names: file text
 * by name, with the ids in `fileIds`. */
type LegacyStoredBin = Record<string, string>

interface StoredFileStore {
  active: string
  userFiles: Record<string, string>
  /** By file id. */
  bin: Record<string, StoredBinnedFile>
  fileIds: Record<string, string>
  folders?: string[]
}

type ParsedFileStore = Partial<
  Omit<StoredFileStore, 'bin'> & {
    bin: Record<string, StoredBinnedFile> | LegacyStoredBin
  }
>

const storedRecord = (files: FileStoreState['userFiles']) =>
  Object.fromEntries(
    Object.entries(files).flatMap(([name, text]) =>
      text.tag === 'loaded' ? [[name, text.val]] : [],
    ),
  )

const storedBin = (bin: FileStoreState['bin']): StoredFileStore['bin'] =>
  Object.fromEntries(
    Object.entries(bin).flatMap(([id, { path, text }]) =>
      text.tag === 'loaded' ? [[id, { path, content: text.val }]] : [],
    ),
  )

/** The localStorage text of a file store. Files whose text is not loaded
 * are left out rather than saved as empty. */
export function serializeFileStore(state: FileStoreState): string {
  const stored: StoredFileStore = {
    ...state,
    userFiles: storedRecord(state.userFiles),
    bin: storedBin(state.bin),
  }
  return JSON.stringify(stored)
}

function ensureFileIds(
  userFiles: Record<string, string>,
  existing: Record<string, string> | undefined,
): Record<string, string> {
  return Object.fromEntries(
    Object.keys(userFiles).map((name) => [
      name,
      existing?.[name] || generateFileId(),
    ]),
  )
}

function binOf(parsed: ParsedFileStore): FileStoreState['bin'] {
  return Object.fromEntries(
    Object.entries(parsed.bin ?? {})
      .map(([key, file]): [string, BinnedFile] =>
        typeof file === 'string'
          ? [
              parsed.fileIds?.[key] || generateFileId(),
              { path: key, text: loadedFileText(file) },
            ]
          : [key, { path: file.path, text: loadedFileText(file.content) }],
      )
      .filter(([, { path }]) => !DEMO_FILE_NAMES.includes(path)),
  )
}

function normalizeState(parsed: ParsedFileStore): FileStoreState {
  const userFiles = { ...parsed.userFiles }
  for (const name of DEMO_FILE_NAMES) delete userFiles[name]

  const state: FileStoreState = {
    active: parsed.active ?? DEMO_FILE_NAMES[0] ?? '',
    userFiles: loadedFiles(userFiles),
    bin: binOf(parsed),
    fileIds: ensureFileIds(userFiles, parsed.fileIds),
    // Optional and absent in stores saved before folders existed: no version
    // bump, old stores load with no explicit folders.
    ...(Array.isArray(parsed.folders) && parsed.folders.length > 0
      ? { folders: parsed.folders.filter((f) => typeof f === 'string') }
      : {}),
  }
  const names = [...DEMO_FILE_NAMES, ...Object.keys(userFiles)]
  return {
    ...state,
    active: names.includes(state.active)
      ? state.active
      : (DEMO_FILE_NAMES[0] ?? ''),
  }
}

function fileIdsNeedMigration(
  stored: ParsedFileStore,
  normalized: FileStoreState,
): boolean {
  return (
    Object.keys(normalized.userFiles).some((name) => !stored.fileIds?.[name]) ||
    Object.keys(normalized.bin).some((id) => !(id in (stored.bin ?? {})))
  )
}

function persistFileStoreMigration(
  raw: string,
  normalized: FileStoreState,
): void {
  try {
    const stored = JSON.parse(raw) as ParsedFileStore
    if (fileIdsNeedMigration(stored, normalized)) {
      localStorage.setItem(FILE_STORE_KEY, serializeFileStore(normalized))
    }
  } catch {
    // ignore migration write failures
  }
}

export function parseStoredFileStore(raw: string): FileStoreState | null {
  try {
    const parsed = JSON.parse(raw) as ParsedFileStore
    if (parsed && typeof parsed.active === 'string' && parsed.userFiles) {
      return normalizeState(parsed)
    }
  } catch {
    // ignore corrupt storage
  }
  return null
}

function readLegacyFileStore(): FileStoreState | null {
  try {
    const legacy = localStorage.getItem(STORAGE_KEY)
    if (legacy != null) {
      const userFiles = { 'untitled.poentaro': legacy }
      return {
        active: 'untitled.poentaro',
        userFiles: loadedFiles(userFiles),
        bin: {},
        fileIds: ensureFileIds(userFiles, undefined),
      }
    }
  } catch {
    // ignore
  }
  return null
}

export function readInitialFileStore(): FileStoreState {
  try {
    const raw = localStorage.getItem(FILE_STORE_KEY)
    if (raw != null) {
      const parsed = parseStoredFileStore(raw)
      if (parsed) {
        persistFileStoreMigration(raw, parsed)
        return parsed
      }
    }
  } catch {
    // ignore
  }

  return readLegacyFileStore() ?? DEFAULT_FILE_STORE
}

export function deserializeFileStore(raw: string): FileStoreState {
  const parsed = parseStoredFileStore(raw)
  if (parsed) {
    persistFileStoreMigration(raw, parsed)
    return parsed
  }
  return readLegacyFileStore() ?? DEFAULT_FILE_STORE
}
