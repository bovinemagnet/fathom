import { writable } from 'svelte/store'

import {
  cancelScan as tauriCancelScan,
  getScanSnapshot as tauriGetScanSnapshot,
  isTauri as tauriIsTauri,
  listVolumes as tauriListVolumes,
  listenToScanEvents as tauriListenToScanEvents,
  startScan as tauriStartScan,
} from '../api/tauri'
import type { Node, ScanEvent, ScanResult, ScanStatus, StartScanRequest, VolumeSummary } from '../api/types'
import { viewStore } from './viewStore'

export type ScanEventHandlers = {
  started?: (event: ScanEvent) => void
  batch?: (events: ScanEvent[]) => void
  completed?: (result: ScanResult) => void
  cancelled?: (result: ScanResult) => void
  failed?: (message: { scan_id: string; error: { message: string } }) => void
}

export type ScanApi = {
  isTauri: boolean
  listVolumes: () => Promise<VolumeSummary[]>
  listenToScanEvents: (handlers: ScanEventHandlers) => Promise<unknown[]>
  startScan: (request: StartScanRequest) => Promise<{ scan_id: string }>
  cancelScan: (scanId: string) => Promise<void>
  getScanSnapshot: (scanId: string) => Promise<ScanResult>
}

const defaultScanApi: ScanApi = {
  isTauri: tauriIsTauri,
  listVolumes: tauriListVolumes,
  listenToScanEvents: tauriListenToScanEvents,
  startScan: tauriStartScan,
  cancelScan: tauriCancelScan,
  getScanSnapshot: tauriGetScanSnapshot,
}

type ProgressState = {
  files_scanned: number
  directories_scanned: number
  apparent_bytes: number
  errors: number
  current_path: string | null
} | null

export type ScanStoreState = {
  activeScanId: string | null
  status: ScanStatus | 'idle'
  nodes: Record<number, Node>
  rootNodeId: number | null
  selectedNodeId: number | null
  progress: ProgressState
  errors: { path: string; kind: string; message: string }[]
  volumes: VolumeSummary[]
  lastFailure: string | null
  currentRequest: StartScanRequest | null
  lastResult: ScanResult | null
}

const initialState: ScanStoreState = {
  activeScanId: null,
  status: 'idle',
  nodes: {},
  rootNodeId: null,
  selectedNodeId: null,
  progress: null,
  errors: [],
  volumes: [],
  lastFailure: null,
  currentRequest: null,
  lastResult: null,
}

export function createScanStore(api: ScanApi = defaultScanApi) {
  const { subscribe, set, update } = writable<ScanStoreState>(initialState)
  let initialized = false

  const replaceFromResult = (result: ScanResult) => {
    const nodes = Object.fromEntries(result.nodes.map((node) => [node.id, node]))
    update((state) => ({
      ...state,
      nodes,
      rootNodeId: result.root_id,
      selectedNodeId: state.selectedNodeId ?? result.root_id,
      status: result.status,
      errors: result.errors,
      progress: {
        files_scanned: result.stats.files_scanned,
        directories_scanned: result.stats.directories_scanned,
        apparent_bytes: result.stats.apparent_bytes,
        errors: result.stats.error_count,
        current_path: state.progress?.current_path ?? null,
      },
      currentRequest: state.currentRequest,
      lastResult: result,
    }))
    viewStore.setSelectedRootNodeId(result.root_id)
  }

  return {
    subscribe,
    initialize: async () => {
      if (initialized || !api.isTauri) {
        initialized = true
        return
      }

      initialized = true
      update((state) => ({ ...state, volumes: [] }))

      try {
        const volumes = await api.listVolumes()
        update((state) => ({ ...state, volumes }))
      } catch (error) {
        update((state) => ({
          ...state,
          lastFailure: error instanceof Error ? error.message : String(error),
        }))
      }

      await api.listenToScanEvents({
        started: (event) => {
          update((state) => ({
            ...state,
            activeScanId: event.scan_id,
            status: 'running',
          }))
        },
        batch: (events) => {
          update((state) => events.reduce(reduceEvent, state))
        },
        completed: (result) => replaceFromResult(result),
        cancelled: (result) => replaceFromResult(result),
        failed: (failure) => {
          update((state) => ({
            ...state,
            status: 'failed',
            lastFailure: failure.error.message,
          }))
        },
      })
    },
    async startScan(request: StartScanRequest) {
      const response = await api.startScan(request)
      viewStore.setSelectedRootNodeId(null)
      update((state) => ({
        ...initialState,
        volumes: state.volumes,
        activeScanId: response.scan_id,
        status: 'pending',
        currentRequest: request,
      }))
    },
    async cancelScan() {
      let scanId: string | null = null
      update((state) => {
        scanId = state.activeScanId
        return { ...state, status: 'cancelling' }
      })
      if (scanId) {
        await api.cancelScan(scanId)
      }
    },
    async rescanCurrent() {
      let request: StartScanRequest | null = null
      update((state) => {
        request = state.currentRequest
        return state
      })
      if (request) {
        const response = await api.startScan(request)
        viewStore.setSelectedRootNodeId(null)
        update((state) => ({
          ...initialState,
          volumes: state.volumes,
          activeScanId: response.scan_id,
          status: 'pending',
          currentRequest: request,
        }))
      }
    },
    async refreshSnapshot() {
      let scanId: string | null = null
      update((state) => {
        scanId = state.activeScanId
        return state
      })
      if (!scanId) return
      try {
        replaceFromResult(await api.getScanSnapshot(scanId))
      } catch (error) {
        update((state) => ({
          ...state,
          lastFailure: error instanceof Error ? error.message : String(error),
        }))
      }
    },
    selectNode(nodeId: number | null) {
      update((state) => ({ ...state, selectedNodeId: nodeId }))
    },
    loadResult(result: ScanResult) {
      viewStore.setSelectedRootNodeId(null)
      replaceFromResult(result)
    },
  }
}

function reduceEvent(state: ScanStoreState, event: ScanEvent): ScanStoreState {
  switch (event.type) {
    case 'nodeDiscovered': {
      return {
        ...state,
        nodes: { ...state.nodes, [event.node.id]: event.node },
        rootNodeId: state.rootNodeId ?? (event.node.parent_id === null ? event.node.id : null),
        selectedNodeId: state.selectedNodeId ?? event.node.id,
      }
    }
    case 'nodeUpdated': {
      const existing = state.nodes[event.node_id]
      if (!existing) {
        return state
      }
      return {
        ...state,
        nodes: {
          ...state.nodes,
          [event.node_id]: {
            ...existing,
            apparent_bytes: event.apparent_bytes,
            physical_bytes: event.physical_bytes,
            file_count: event.file_count,
            directory_count: event.directory_count,
            child_count: event.child_count,
          },
        },
      }
    }
    case 'directoryCompleted': {
      const existing = state.nodes[event.node_id]
      if (!existing) {
        return state
      }
      return {
        ...state,
        nodes: {
          ...state.nodes,
          [event.node_id]: {
            ...existing,
            apparent_bytes: event.apparent_bytes,
            file_count: event.file_count,
            directory_count: event.directory_count,
            scan_state: 'complete',
          },
        },
      }
    }
    case 'scanProgress':
      return {
        ...state,
        status: state.status === 'pending' ? 'running' : state.status,
        progress: {
          files_scanned: event.files_scanned,
          directories_scanned: event.directories_scanned,
          apparent_bytes: event.apparent_bytes,
          errors: event.errors,
          current_path: event.current_path,
        },
      }
    case 'scanError':
      return {
        ...state,
        errors: [...state.errors, event.error],
      }
    case 'scanStarted':
      return {
        ...state,
        activeScanId: event.scan_id,
        status: 'running',
      }
    case 'scanCompleted':
      return {
        ...state,
        status: state.errors.length > 0 ? 'completedWithErrors' : 'completed',
      }
    case 'scanCancelled':
      return {
        ...state,
        status: 'cancelled',
      }
    case 'scanFailed':
      return {
        ...state,
        status: 'failed',
        lastFailure: event.error.message,
      }
    default:
      return state
  }
}

export const scanStore = createScanStore()
