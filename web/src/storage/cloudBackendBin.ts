import {
  type FileStoreState,
  deleteBinnedFile as pureDeleteBinnedFile,
  restoreFile as pureRestoreFile,
} from '../fileStore'
import { addedName } from './cloudBackendNaming'
import type { OutboxLooper } from './outbox/outboxLooper'
import type { StorageBackend } from './types'

interface BinOperationDependencies {
  ensureWasm: () => Promise<void>
  whenReady: () => Promise<void>
  looper: OutboxLooper
  trashedFileId: (state: FileStoreState, name: string) => string
  activeIdByName: Map<string, string>
  trashedIdByName: Map<string, string>
}

/** What the cloud backend does to files that are in the bin. */
export function createBinOperations({
  ensureWasm,
  whenReady,
  looper,
  trashedFileId,
  activeIdByName,
  trashedIdByName,
}: BinOperationDependencies): Pick<
  StorageBackend,
  'restoreFile' | 'deleteBinnedFile'
> {
  return {
    async restoreFile(state, name) {
      await ensureWasm()
      const nextState = pureRestoreFile(state, name)
      const newName = addedName(state, nextState)
      if (!newName) return nextState
      const id = trashedFileId(state, name)
      trashedIdByName.delete(name)
      activeIdByName.set(newName, id)
      await whenReady()
      await looper.enqueue(id, { tag: 'restore-file' })
      return nextState
    },

    async deleteBinnedFile(state, name) {
      await ensureWasm()
      const nextState = pureDeleteBinnedFile(state, name)
      if (nextState === state) return nextState
      const id = trashedFileId(state, name)
      trashedIdByName.delete(name)
      await whenReady()
      await looper.enqueue(id, { tag: 'delete-trashed-file' })
      return nextState
    },
  }
}
