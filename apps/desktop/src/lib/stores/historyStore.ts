import { writable } from 'svelte/store'

import {
  deleteSnapshot as tauriDeleteSnapshot,
  isTauri as tauriIsTauri,
  listSnapshots as tauriListSnapshots,
  loadSnapshot as tauriLoadSnapshot,
  saveSnapshot as tauriSaveSnapshot,
} from '../api/tauri'
import type { ScanResult, SnapshotMeta } from '../api/types'
import { scanStore } from './scanStore'

export type HistoryApi = {
  isTauri: boolean
  listSnapshots: () => Promise<SnapshotMeta[]>
  saveSnapshot: (result: ScanResult) => Promise<SnapshotMeta>
  loadSnapshot: (id: string) => Promise<ScanResult>
  deleteSnapshot: (id: string) => Promise<void>
}

const defaultHistoryApi: HistoryApi = {
  isTauri: tauriIsTauri,
  listSnapshots: tauriListSnapshots,
  saveSnapshot: tauriSaveSnapshot,
  loadSnapshot: tauriLoadSnapshot,
  deleteSnapshot: tauriDeleteSnapshot,
}

export type HistoryState = {
  snapshots: SnapshotMeta[]
  error: string | null
}

const initialState: HistoryState = { snapshots: [], error: null }

export function createHistoryStore(
  api: HistoryApi = defaultHistoryApi,
  loadResult: (result: ScanResult) => void = scanStore.loadResult,
) {
  const { subscribe, update } = writable<HistoryState>(initialState)

  const fail = (error: unknown) =>
    update((state) => ({ ...state, error: error instanceof Error ? error.message : String(error) }))

  return {
    subscribe,
    async refresh() {
      if (!api.isTauri) return
      try {
        const snapshots = await api.listSnapshots()
        update((state) => ({ ...state, snapshots, error: null }))
      } catch (error) {
        fail(error)
      }
    },
    async save(result: ScanResult) {
      try {
        await api.saveSnapshot(result)
        await this.refresh()
      } catch (error) {
        fail(error)
      }
    },
    async open(id: string) {
      try {
        loadResult(await api.loadSnapshot(id))
      } catch (error) {
        fail(error)
      }
    },
    async remove(id: string) {
      try {
        await api.deleteSnapshot(id)
        update((state) => ({ ...state, snapshots: state.snapshots.filter((s) => s.id !== id) }))
      } catch (error) {
        fail(error)
      }
    },
  }
}

export const historyStore = createHistoryStore()
