import {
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
  activeIdByName: Map<string, string>
}

/** What the cloud backend does to files that are in the bin. */
export function createBinOperations({
  ensureWasm,
  whenReady,
  looper,
  activeIdByName,
}: BinOperationDependencies): Pick<
  StorageBackend,
  'restoreFile' | 'deleteBinnedFile'
> {
  return {
    async restoreFile(state, fileId) {
      await ensureWasm()
      const nextState = pureRestoreFile(state, fileId)
      const newName = addedName(state, nextState)
      if (!newName) return nextState
      activeIdByName.set(newName, fileId)
      await whenReady()
      await looper.enqueue(fileId, { tag: 'restore-file' })
      return nextState
    },

    async deleteBinnedFile(state, fileId) {
      await ensureWasm()
      const nextState = pureDeleteBinnedFile(state, fileId)
      if (nextState === state) return nextState
      await whenReady()
      await looper.enqueue(fileId, { tag: 'delete-trashed-file' })
      return nextState
    },
  }
}
