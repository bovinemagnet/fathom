import { get } from 'svelte/store'
import { describe, expect, it, vi } from 'vitest'

import type { ScanResult, SnapshotMeta } from '../api/types'
import { createHistoryStore, type HistoryApi } from './historyStore'

function meta(overrides: Partial<SnapshotMeta> = {}): SnapshotMeta {
  return {
    id: 'snap-1',
    root_path: '/tmp/root',
    saved_at: 100,
    apparent_bytes: 5,
    file_count: 1,
    directory_count: 1,
    error_count: 0,
    status: 'completed',
    ...overrides,
  }
}

function result(): ScanResult {
  return {
    scan_id: 'scan-1',
    root_id: 0,
    nodes: [],
    stats: { files_scanned: 1, directories_scanned: 1, apparent_bytes: 5, error_count: 0 },
    errors: [],
    status: 'completed',
  }
}

function createFakeApi(snapshots: SnapshotMeta[]): HistoryApi {
  return {
    isTauri: true,
    listSnapshots: vi.fn(async () => snapshots),
    saveSnapshot: vi.fn(async () => meta()),
    loadSnapshot: vi.fn(async () => result()),
    deleteSnapshot: vi.fn(async () => undefined),
  }
}

describe('historyStore', () => {
  it('refreshes the snapshot list', async () => {
    const api = createFakeApi([meta()])
    const store = createHistoryStore(api, () => {})
    await store.refresh()
    expect(get(store).snapshots).toHaveLength(1)
  })

  it('opens a snapshot by loading it into the scan view', async () => {
    const api = createFakeApi([meta()])
    const loadResult = vi.fn()
    const store = createHistoryStore(api, loadResult)
    await store.open('snap-1')
    expect(api.loadSnapshot).toHaveBeenCalledWith('snap-1')
    expect(loadResult).toHaveBeenCalledWith(result())
  })

  it('removes a snapshot from the list', async () => {
    const api = createFakeApi([meta({ id: 'a' }), meta({ id: 'b' })])
    const store = createHistoryStore(api, () => {})
    await store.refresh()
    await store.remove('a')
    expect(api.deleteSnapshot).toHaveBeenCalledWith('a')
    expect(get(store).snapshots.map((s) => s.id)).toEqual(['b'])
  })
})
