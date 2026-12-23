import { beforeAll, describe, expect, it } from 'vitest'
import {
  createFile,
  deleteFile,
  deleteFolder,
  duplicateFile,
  type FileStoreState,
  importSharedFile,
  loadedFiles,
  loadedFileText,
  moveFolder,
  renameFile,
  restoreFile,
} from './fileStore'
import {
  deserializeFileStore,
  serializeFileStore,
} from './fileStorePersistence'
import { fileTreeRows } from './fileStoreQueries'
import { loadWasmForTests } from './testing/loadWasmForTests'

beforeAll(loadWasmForTests)

function makeState(overrides: Partial<FileStoreState>): FileStoreState {
  return {
    active: 'a.poentaro',
    userFiles: loadedFiles({}),
    bin: {},
    fileIds: {},
    ...overrides,
  }
}

describe('file store operations delegated to Rust', () => {
  it('creates a named file inside a folder', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'Hymns/a.poentaro': 'x' }),
      fileIds: { 'Hymns/a.poentaro': 'id-1' },
    })
    const next = createFile(state, 'Hymns', 'Psalm')
    expect(next.active).toBe('Hymns/Psalm.poentaro')
  })

  it('duplicates in the same folder', () => {
    const state = makeState({
      active: 'A/b.poentaro',
      userFiles: loadedFiles({ 'A/b.poentaro': 'content' }),
      fileIds: { 'A/b.poentaro': 'id-b' },
    })
    expect(duplicateFile(state).active).toBe('A/b 2.poentaro')
  })

  it('moves a file between folders keeping its id', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'a.poentaro': 'content' }),
      fileIds: { 'a.poentaro': 'id-a' },
    })
    const next = renameFile(state, 'a.poentaro', 'X/Y/a')
    expect(next.userFiles).toEqual(loadedFiles({ 'X/Y/a.poentaro': 'content' }))
    expect(next.fileIds['X/Y/a.poentaro']).toBe('id-a')
  })

  it('returns the same state object when an operation is rejected', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'a.poentaro': '1', 'b.poentaro': '2' }),
      fileIds: { 'a.poentaro': 'id-a', 'b.poentaro': 'id-b' },
    })
    expect(renameFile(state, 'a.poentaro', 'b.poentaro')).toBe(state)
  })

  it('moves a folder as a batch and reports every change', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'A/x.poentaro': '1', 'A/B/y.poentaro': '2' }),
      fileIds: { 'A/x.poentaro': 'id-x', 'A/B/y.poentaro': 'id-y' },
      folders: ['A/Empty'],
    })
    const result = moveFolder(state, 'A', 'Z')
    expect(result.ok).toBe(true)
    if (!result.ok) return
    expect(Object.keys(result.state.userFiles).sort()).toEqual([
      'Z/B/y.poentaro',
      'Z/x.poentaro',
    ])
    expect(result.state.folders).toEqual(['Z/Empty'])
    expect(result.state.fileIds['Z/x.poentaro']).toBe('id-x')
    expect(result.changes).toHaveLength(3)
  })

  it('rejects a colliding folder move without changing anything', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'A/x.poentaro': '1', 'B/y.poentaro': '2' }),
      fileIds: { 'A/x.poentaro': 'id-x', 'B/y.poentaro': 'id-y' },
    })
    const result = moveFolder(state, 'A', 'B')
    expect(result.ok).toBe(false)
    if (result.ok) return
    expect(result.failure.kind).toBe('collision')
  })

  it('deletes a folder to the bin and restores a file into the recreated folder', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'A/B/y.poentaro': '2' }),
      fileIds: { 'A/B/y.poentaro': 'id-y' },
    })
    const deleted = deleteFolder(state, 'A')
    expect(deleted.userFiles).toEqual({})
    expect(deleted.bin).toEqual({
      'id-y': { path: 'A/B/y.poentaro', text: loadedFileText('2') },
    })
    const restored = restoreFile(deleted, 'id-y')
    expect(restored.userFiles).toEqual(loadedFiles({ 'A/B/y.poentaro': '2' }))
    expect(restored.fileIds['A/B/y.poentaro']).toBe('id-y')
  })

  it('bins a single file under its full path', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'A/y.poentaro': '2' }),
      fileIds: { 'A/y.poentaro': 'id-y' },
    })
    expect(deleteFile(state, 'A/y.poentaro').bin).toEqual({
      'id-y': { path: 'A/y.poentaro', text: loadedFileText('2') },
    })
  })

  it('creates or imports a file under the name of a binned one', () => {
    const state = makeState({
      bin: { 'id-a': { path: 'a.poentaro', text: loadedFileText('old') } },
    })
    for (const next of [
      createFile(state, undefined, 'a'),
      importSharedFile(state, 'a', 'new'),
    ]) {
      expect(Object.keys(next.userFiles)).toEqual(['a.poentaro'])
      expect(next.fileIds['a.poentaro']).not.toBe('id-a')
      expect(next.bin).toEqual(state.bin)
    }
  })

  it('lists the tree as sorted display rows', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'b.poentaro': '', 'A/z.poentaro': '' }),
      folders: ['Empty'],
    })
    expect(
      fileTreeRows(state).map((row) => [row.path, row.depth, row.isFolder]),
    ).toEqual([
      ['A', 0, true],
      ['A/z.poentaro', 1, false],
      ['Empty', 0, true],
      ['b.poentaro', 0, false],
    ])
  })
})

describe('persistence of the bin', () => {
  const binned = (path: string, text: string) => ({
    path,
    text: loadedFileText(text),
  })

  it('reads a bin saved by name, taking the ids from fileIds', () => {
    const state = deserializeFileStore(
      JSON.stringify({
        active: 'a.poentaro',
        userFiles: { 'a.poentaro': 'x' },
        bin: { 'b.poentaro': 'gone' },
        fileIds: { 'a.poentaro': 'id-a', 'b.poentaro': 'id-b' },
      }),
    )
    expect(state.bin).toEqual({ 'id-b': binned('b.poentaro', 'gone') })
    expect(state.fileIds).toEqual({ 'a.poentaro': 'id-a' })
  })

  it('keeps files deleted under one name apart across a save', () => {
    const state = makeState({
      userFiles: loadedFiles({ 'a.poentaro': 'live' }),
      fileIds: { 'a.poentaro': 'id-3' },
      bin: {
        'id-1': binned('a.poentaro', 'first'),
        'id-2': binned('a.poentaro', 'second'),
      },
    })
    expect(deserializeFileStore(serializeFileStore(state))).toEqual(state)
  })
})

describe('persistence of the optional folders field', () => {
  it('loads an old store without folders', () => {
    const state = deserializeFileStore(
      JSON.stringify({
        active: 'a.poentaro',
        userFiles: { 'a.poentaro': 'x' },
        bin: {},
        fileIds: { 'a.poentaro': 'id-a' },
      }),
    )
    expect(state.folders).toBeUndefined()
    expect(state.userFiles).toEqual(loadedFiles({ 'a.poentaro': 'x' }))
  })

  it('keeps folders and a nested active file when present', () => {
    const state = deserializeFileStore(
      JSON.stringify({
        active: 'A/a.poentaro',
        userFiles: { 'A/a.poentaro': 'x' },
        bin: {},
        fileIds: { 'A/a.poentaro': 'id-a' },
        folders: ['A/Empty', 3],
      }),
    )
    expect(state.folders).toEqual(['A/Empty'])
    expect(state.active).toBe('A/a.poentaro')
  })
})
