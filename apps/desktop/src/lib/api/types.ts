export type ScanStatus =
  | 'pending'
  | 'running'
  | 'cancelling'
  | 'cancelled'
  | 'completed'
  | 'completedWithErrors'
  | 'failed'

export type NodeKind =
  | 'file'
  | 'directory'
  | 'symlink'
  | 'junction'
  | 'mountPoint'
  | 'special'
  | 'unknown'

export type NodeScanState = 'pending' | 'scanning' | 'complete' | 'partial' | 'error'

export type ScanErrorKind =
  | 'permissionDenied'
  | 'notFound'
  | 'invalidPath'
  | 'tooManyOpenFiles'
  | 'loopDetected'
  | 'metadataUnavailable'
  | 'io'
  | 'unknown'

export interface ScanError {
  path: string
  kind: ScanErrorKind
  message: string
}

export interface Node {
  id: number
  parent_id: number | null
  name: string
  path: string
  kind: NodeKind
  apparent_bytes: number
  physical_bytes: number | null
  file_count: number
  directory_count: number
  child_count: number
  children: number[]
  extension: string | null
  modified_at: number | null
  scan_state: NodeScanState
  errors: ScanError[]
}

export interface ScanStats {
  files_scanned: number
  directories_scanned: number
  apparent_bytes: number
  error_count: number
}

export interface ScanResult {
  scan_id: string
  root_id: number
  nodes: Node[]
  stats: ScanStats
  errors: ScanError[]
  status: ScanStatus
}

export interface StartScanRequest {
  root_path: string
  follow_symlinks: boolean
  include_hidden: boolean
  stay_on_same_filesystem: boolean
  calculate_physical_size: boolean
}

export interface StartScanResponse {
  scan_id: string
}

export interface SnapshotMeta {
  id: string
  root_path: string
  saved_at: number
  apparent_bytes: number
  file_count: number
  directory_count: number
  error_count: number
  status: ScanStatus
}

export interface VolumeSummary {
  id: string
  name: string
  path: string
  total_bytes: number | null
  available_bytes: number | null
  removable: boolean | null
  kind: string | null
}

export type ScanEvent =
  | { type: 'scanStarted'; scan_id: string; root_path: string }
  | { type: 'nodeDiscovered'; scan_id: string; node: Node }
  | {
      type: 'nodeUpdated'
      scan_id: string
      node_id: number
      apparent_bytes: number
      physical_bytes: number | null
      file_count: number
      directory_count: number
      child_count: number
    }
  | {
      type: 'directoryCompleted'
      scan_id: string
      node_id: number
      apparent_bytes: number
      file_count: number
      directory_count: number
    }
  | {
      type: 'scanProgress'
      scan_id: string
      files_scanned: number
      directories_scanned: number
      apparent_bytes: number
      errors: number
      current_path: string | null
    }
  | { type: 'scanError'; scan_id: string; error: ScanError }
  | { type: 'scanCompleted'; scan_id: string; stats: ScanStats }
  | { type: 'scanCancelled'; scan_id: string; stats: ScanStats }
  | { type: 'scanFailed'; scan_id: string; error: ScanError }
