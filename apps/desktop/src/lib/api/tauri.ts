import { invoke } from '@tauri-apps/api/core'
import { listen, type Event, type UnlistenFn } from '@tauri-apps/api/event'

import type { ScanEvent, ScanResult, StartScanRequest, StartScanResponse, VolumeSummary } from './types'

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown
  }
}

export const isTauri = typeof window !== 'undefined' && typeof window.__TAURI_INTERNALS__ !== 'undefined'

export async function startScan(request: StartScanRequest): Promise<StartScanResponse> {
  return invoke<StartScanResponse>('start_scan', { request })
}

export async function cancelScan(scanId: string): Promise<void> {
  return invoke('cancel_scan', { scanId })
}

export async function getScanSnapshot(scanId: string): Promise<ScanResult> {
  return invoke<ScanResult>('get_scan_snapshot', { scanId })
}

export async function chooseFolder(): Promise<string | null> {
  return invoke<string | null>('choose_folder')
}

export async function revealInFileManager(path: string): Promise<void> {
  return invoke('reveal_in_file_manager', { path })
}

export async function openPath(path: string): Promise<void> {
  return invoke('open_path', { path })
}

export async function listVolumes(): Promise<VolumeSummary[]> {
  return invoke<VolumeSummary[]>('list_volumes')
}

export async function listenToScanEvents(handlers: {
  started?: (event: ScanEvent) => void
  batch?: (events: ScanEvent[]) => void
  completed?: (result: ScanResult) => void
  cancelled?: (result: ScanResult) => void
  failed?: (message: { scan_id: string; error: { message: string } }) => void
}): Promise<UnlistenFn[]> {
  const subscriptions = await Promise.all([
    listen('scan://started', (event: Event<ScanEvent>) => handlers.started?.(event.payload)),
    listen('scan://batch', (event: Event<ScanEvent[]>) => handlers.batch?.(event.payload)),
    listen('scan://completed', (event: Event<ScanResult>) => handlers.completed?.(event.payload)),
    listen('scan://cancelled', (event: Event<ScanResult>) => handlers.cancelled?.(event.payload)),
    listen('scan://failed', (event: Event<{ scan_id: string; error: { message: string } }>) =>
      handlers.failed?.(event.payload),
    ),
  ])

  return subscriptions
}
