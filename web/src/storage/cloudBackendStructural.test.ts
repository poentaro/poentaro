import { describe, expect, it } from 'vitest'
import {
  DEMO_FILE_NAMES,
  type FileStoreState,
  loadedFiles,
  loadedFileText,
} from '../fileStore'
import { createTestBackend } from './cloudBackendTestHelpers'

const CREATE = 'create file _ at _ content _'
const WRITE = 'write file _ at revision _ content _'

const emptyState: FileStoreState = {
  active: DEMO_FILE_NAMES[0] ?? '',
  userFiles: loadedFiles({}),
  bin: {},
  fileIds: {},
}

const stateWithFile: FileStoreState = {
  active: 'a.poentaro',
  userFiles: loadedFiles({ 'a.poentaro': 'content' }),
  bin: {
    'id-binned': { path: 'binned.poentaro', text: loadedFileText('old') },
  },
  fileIds: { 'a.poentaro': 'id-a' },
}

/** A backend whose server never answers. */
function unanswered() {
  const harness = createTestBackend()
  harness.server.hang()
  return harness
}

function queuedTags(
  looper: ReturnType<typeof createTestBackend>['looper'],
  fileId: string,
): string[] {
  const lane = looper.snapshot().queue.lanes.find((l) => l.fileId === fileId)
  return lane?.messages.map(({ message }) => message.tag) ?? []
}

describe('createCloudBackend: structural operations are applied locally at once', () => {
  it('createFile returns the new file and queues a create-file message', async () => {
    const { backend, looper } = unanswered()

    const next = await backend.createFile(emptyState, undefined, 'untitled')

    expect(next.active).toBe('untitled.poentaro')
    const id = next.fileIds['untitled.poentaro'] ?? ''
    expect(queuedTags(looper, id)).toEqual(['create-file'])
  })

  it('renameFile returns the renamed state and queues a rename-file message', async () => {
    const { backend, looper } = unanswered()

    const next = await backend.renameFile(
      stateWithFile,
      'a.poentaro',
      'b.poentaro',
    )

    expect(next.userFiles).toHaveProperty('b.poentaro')
    expect(queuedTags(looper, 'id-a')).toEqual(['rename-file'])
  })

  it('deleteFile moves the file to the bin and queues a trash-file message', async () => {
    const { backend, looper } = unanswered()

    const next = await backend.deleteFile(stateWithFile, 'a.poentaro')

    expect(next.bin['id-a']?.path).toBe('a.poentaro')
    expect(queuedTags(looper, 'id-a')).toEqual(['trash-file'])
  })

  it('restoreFile brings the file back and queues a restore-file message', async () => {
    const { backend, looper } = unanswered()

    const next = await backend.restoreFile(stateWithFile, 'id-binned')

    expect(next.userFiles).toHaveProperty('binned.poentaro')
    expect(queuedTags(looper, 'id-binned')).toEqual(['restore-file'])
  })

  it('deleteBinnedFile forgets the file and queues a delete-trashed-file message', async () => {
    const { backend, looper } = unanswered()

    const next = await backend.deleteBinnedFile(stateWithFile, 'id-binned')

    expect(next.bin).toEqual({})
    expect(next.fileIds).toEqual({ 'a.poentaro': 'id-a' })
    expect(queuedTags(looper, 'id-binned')).toEqual(['delete-trashed-file'])
  })
})

describe('createCloudBackend: ordering within a file', () => {
  async function createThenEditOffline() {
    const harness = createTestBackend()
    harness.server.failNext(CREATE, new TypeError('Failed to fetch'))
    const created = await harness.backend.createFile(
      emptyState,
      undefined,
      'untitled',
    )
    await harness.backend.saveContent({
      ...created,
      userFiles: loadedFiles({
        ...created.userFiles,
        'untitled.poentaro': 'edited',
      }),
    })
    await harness.looper.whenIdle()
    return { ...harness, id: created.fileIds['untitled.poentaro'] ?? '' }
  }

  it('keeps a save behind the offline creation of the same file', async () => {
    const { backend, looper, id } = await createThenEditOffline()

    expect(queuedTags(looper, id)[0]).toBe('create-file')
    expect(backend.status()).toBe('offline')
  })

  it('sends the create before the save once the network is back', async () => {
    const { backend, looper, server, wake, advance, id } =
      await createThenEditOffline()

    advance(120_000)
    wake()
    await looper.whenIdle()

    expect(server.calls.map(({ method }) => method)).toEqual([
      CREATE,
      CREATE,
      WRITE,
    ])
    expect(server.lastCall()?.args).toEqual([id, 0, 'edited'])
    expect(backend.status()).toBe('idle')
  })
})

describe('createCloudBackend: the name of a deleted file', () => {
  const CONTENT = { id: 'id-a', path: 'a.poentaro', content: 'content' }

  it('goes to a new file, though the delete has to be retried first', async () => {
    const { backend, looper, server, wake, advance } = createTestBackend([
      CONTENT,
    ])
    server.failNext('trash file _', new TypeError('Failed to fetch'))

    const deleted = await backend.deleteFile(stateWithFile, 'a.poentaro')
    advance(1)
    const created = await backend.createFile(deleted, undefined, 'a')
    await looper.whenIdle()
    advance(120_000)
    wake()
    await looper.whenIdle()

    expect(server.callsTo(CREATE).map(({ args }) => args[1])).toEqual([
      'a.poentaro',
    ])
    expect(Object.keys((await backend.load()).userFiles)).toEqual([
      'a.poentaro',
    ])
    expect(created.fileIds['a.poentaro']).not.toBe('id-a')
  })

  it('shows a restored file under its new name before the restore is sent', async () => {
    const { backend, server } = createTestBackend([
      { ...CONTENT, trashedAt: 1 },
      { id: 'id-new', path: 'a.poentaro', content: 'new' },
    ])
    const loaded = await backend.load()
    server.hang('restore file _')

    const restored = await backend.restoreFile(loaded, 'id-a')

    expect(restored.fileIds).toEqual({
      'a.poentaro': 'id-new',
      'a 2.poentaro': 'id-a',
    })
    expect((await backend.load()).fileIds).toEqual(restored.fileIds)
  })
})

describe('createCloudBackend: a name collision found at delivery time', () => {
  it('renames the local file to the name the outbox picked', async () => {
    const { backend, looper, server } = createTestBackend([
      { id: 'other', path: 'untitled.poentaro', content: '' },
    ])
    const renames: Array<{ from: string; to: string }> = []
    backend.onLocalRename(({ from, to }) => renames.push({ from, to }))

    await backend.createFile(emptyState, undefined, 'untitled')
    await looper.whenIdle()

    expect(server.callsTo(CREATE).map(({ args }) => args[1])).toEqual([
      'untitled.poentaro',
      'untitled 2.poentaro',
    ])
    expect(renames).toEqual([
      { from: 'untitled.poentaro', to: 'untitled 2.poentaro' },
    ])
    expect(backend.status()).toBe('idle')
  })

  it('renames the local file after a rename collides', async () => {
    const { backend, looper, server } = createTestBackend([
      { id: 'id-a', path: 'a.poentaro', content: 'content' },
      { id: 'other', path: 'b.poentaro', content: '' },
    ])
    const renames: Array<{ from: string; to: string }> = []
    backend.onLocalRename(({ from, to }) => renames.push({ from, to }))

    await backend.renameFile(stateWithFile, 'a.poentaro', 'b.poentaro')
    await looper.whenIdle()

    expect(server.file('id-a')?.path).toBe('b 2.poentaro')
    expect(renames).toEqual([{ from: 'b.poentaro', to: 'b 2.poentaro' }])
  })
})
