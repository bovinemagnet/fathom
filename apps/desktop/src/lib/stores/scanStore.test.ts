import { get } from 'svelte/store'
import { describe, expect, it, vi } from 'vitest'

import type { Node, ScanEvent, ScanResult, StartScanRequest, VolumeSummary } from '../api/types'
import { createScanStore, type ScanApi, type ScanEventHandlers } from './scanStore'
import { viewStore } from './viewStore'

function node(overrides: Partial<Node>): Node {
  return {
    id: 0,
    parent_id: null,
    name: '',
    path: '',
    kind: 'directory',
    apparent_bytes: 0,
    physical_bytes: null,
    file_count: 0,
    directory_count: 0,
    child_count: 0,
    children: [],
    extension: null,
    modified_at: null,
    scan_state: 'complete',
    errors: [],
    ...overrides,
  }
}

function result(overrides: Partial<ScanResult> = {}): ScanResult {
  const root = node({
    id: 0,
    name: 'root',
    path: '/tmp/root',
    apparent_bytes: 5,
    file_count: 1,
    children: [1],
  })
  const child = node({
    id: 1,
    parent_id: 0,
    name: 'a.txt',
    path: '/tmp/root/a.txt',
    kind: 'file',
    apparent_bytes: 5,
    file_count: 1,
    extension: 'txt',
  })

  return {
    scan_id: 'scan-1',
    root_id: 0,
    nodes: [root, child],
    stats: {
      files_scanned: 1,
      directories_scanned: 1,
      apparent_bytes: 5,
      error_count: 0,
    },
    errors: [],
    status: 'completed',
    ...overrides,
  }
}

function request(): StartScanRequest {
  return {
    root_path: '/tmp/root',
    follow_symlinks: false,
    include_hidden: true,
    stay_on_same_filesystem: false,
    calculate_physical_size: false,
  }
}

function createFakeApi() {
  let handlers: ScanEventHandlers | null = null
  const volumes: VolumeSummary[] = [
    {
      id: 'volume-0',
      name: 'Macintosh HD',
      path: '/',
      total_bytes: null,
      available_bytes: null,
      removable: null,
      kind: 'filesystem',
    },
  ]
  const api: ScanApi = {
    isTauri: true,
    listVolumes: vi.fn(async () => volumes),
    listenToScanEvents: vi.fn(async (nextHandlers) => {
      handlers = nextHandlers
      return []
    }),
    startScan: vi.fn(async () => ({ scan_id: 'scan-1' })),
    cancelScan: vi.fn(async () => undefined),
    getScanSnapshot: vi.fn(async () => result()),
  }

  return {
    api,
    emitStarted(event: ScanEvent) {
      handlers?.started?.(event)
    },
    emitBatch(events: ScanEvent[]) {
      handlers?.batch?.(events)
    },
  }
}

describe('scanStore', () => {
  it('starts empty', () => {
    const { api } = createFakeApi()
    const scanStore = createScanStore(api)

    const state = get(scanStore)
    expect(state.status).toBe('idle')
    expect(state.rootNodeId).toBeNull()
    expect(Object.keys(state.nodes)).toHaveLength(0)
  })

  it('loads volumes and reduces batched scan events', async () => {
    const { api, emitBatch, emitStarted } = createFakeApi()
    const scanStore = createScanStore(api)
    await scanStore.initialize()

    emitStarted({ type: 'scanStarted', scan_id: 'scan-1', root_path: '/tmp/root' })
    emitBatch([
      { type: 'nodeDiscovered', scan_id: 'scan-1', node: result().nodes[0] },
      {
        type: 'scanProgress',
        scan_id: 'scan-1',
        files_scanned: 1,
        directories_scanned: 1,
        apparent_bytes: 5,
        errors: 0,
        current_path: '/tmp/root/a.txt',
      },
    ])

    expect(get(scanStore).volumes).toHaveLength(1)
    expect(get(scanStore).status).toBe('running')
    expect(get(scanStore).rootNodeId).toBe(0)
    expect(get(scanStore).progress?.current_path).toBe('/tmp/root/a.txt')
  })

  it('clears a drilled-in view root when a new scan starts', async () => {
    const { api } = createFakeApi()
    const scanStore = createScanStore(api)

    // Simulate the user having drilled into a sub-folder of a previous scan.
    viewStore.setSelectedRootNodeId(5)
    await scanStore.startScan(request())

    // A new scan must not keep pointing at a stale root from the previous scan.
    expect(get(viewStore).selectedRootNodeId).toBeNull()
  })

  it('clears a drilled-in view root when rescanning', async () => {
    const { api } = createFakeApi()
    const scanStore = createScanStore(api)

    await scanStore.startScan(request())
    viewStore.setSelectedRootNodeId(7)
    await scanStore.rescanCurrent()

    expect(get(viewStore).selectedRootNodeId).toBeNull()
  })

  it('rescans with the previous request', async () => {
    const { api } = createFakeApi()
    const scanStore = createScanStore(api)

    await scanStore.startScan(request())
    await scanStore.rescanCurrent()

    expect(api.startScan).toHaveBeenCalledTimes(2)
    expect(api.startScan).toHaveBeenLastCalledWith(request())
  })

  it('refreshes from a backend snapshot', async () => {
    const { api } = createFakeApi()
    const scanStore = createScanStore(api)

    await scanStore.startScan(request())
    await scanStore.refreshSnapshot()

    expect(api.getScanSnapshot).toHaveBeenCalledWith('scan-1')
    expect(get(scanStore).status).toBe('completed')
    expect(get(scanStore).nodes[1].name).toBe('a.txt')
  })
})
