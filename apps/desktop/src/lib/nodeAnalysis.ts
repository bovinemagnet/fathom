import type { Node } from './api/types'

export type SortKey = 'name' | 'kind' | 'apparent_bytes' | 'file_count' | 'directory_count' | 'modified_at'
export type SortDirection = 'asc' | 'desc'
export type SizeMode = 'apparent' | 'physical'

/**
 * The byte count to display/compare for a node in the current size mode.
 * Falls back to apparent size when physical size was not calculated.
 */
export function sizeOf(node: Node, sizeMode: SizeMode = 'apparent'): number {
  if (sizeMode === 'physical' && node.physical_bytes !== null) {
    return node.physical_bytes
  }
  return node.apparent_bytes
}

export type FileTypeSummary = {
  label: string
  apparentBytes: number
  count: number
  percentage: number
}

export function getNodeChildren(nodeId: number | null, nodes: Record<number, Node>): Node[] {
  if (nodeId === null) return []
  const node = nodes[nodeId]
  if (!node) return []
  return node.children.map((childId) => nodes[childId]).filter(Boolean)
}

export function getBreadcrumbs(nodeId: number | null, nodes: Record<number, Node>): Node[] {
  if (nodeId === null) return []

  const breadcrumbs: Node[] = []
  const visited = new Set<number>()
  let current: Node | undefined = nodes[nodeId]

  while (current && !visited.has(current.id)) {
    visited.add(current.id)
    breadcrumbs.push(current)
    current = current.parent_id === null ? undefined : nodes[current.parent_id]
  }

  return breadcrumbs.reverse()
}

export function sortNodes(
  nodes: Node[],
  sortKey: SortKey,
  direction: SortDirection,
  sizeMode: SizeMode = 'apparent',
): Node[] {
  const sign = direction === 'asc' ? 1 : -1
  return [...nodes].sort((a, b) => {
    if (sortKey === 'name' || sortKey === 'kind') {
      return sign * a[sortKey].localeCompare(b[sortKey])
    }

    if (sortKey === 'apparent_bytes') {
      return sign * (sizeOf(a, sizeMode) - sizeOf(b, sizeMode))
    }

    return sign * ((a[sortKey] ?? 0) - (b[sortKey] ?? 0))
  })
}

export function filterNodes(nodes: Node[], query: string): Node[] {
  const normalized = query.trim().toLowerCase()
  if (!normalized) return nodes

  return nodes.filter((node) => {
    const haystack = `${node.name} ${node.path} ${node.kind} ${node.extension ?? ''}`.toLowerCase()
    return haystack.includes(normalized)
  })
}

/**
 * Searches the whole scan tree for nodes whose name contains the query
 * (case-insensitive), ranked largest-apparent-size first. Empty query → [].
 */
export function searchNodes(query: string, nodes: Record<number, Node>, limit = 50): Node[] {
  const normalized = query.trim().toLowerCase()
  if (!normalized) return []

  return Object.values(nodes)
    .filter((node) => node.name.toLowerCase().includes(normalized))
    .sort((a, b) => b.apparent_bytes - a.apparent_bytes)
    .slice(0, limit)
}

export function getLargestChildren(
  nodeId: number | null,
  nodes: Record<number, Node>,
  limit = 8,
  sizeMode: SizeMode = 'apparent',
): Node[] {
  return sortNodes(getNodeChildren(nodeId, nodes), 'apparent_bytes', 'desc', sizeMode).slice(0, limit)
}

export type DeveloperCache = {
  label: string
  hint: string
}

/**
 * Known developer-cache folder names (lower-cased) mapped to a human label.
 * Drawn from PRD §15 "Developer Cache Intelligence".
 */
const DEVELOPER_CACHE_FOLDERS: Record<string, string> = {
  node_modules: 'Node.js dependencies',
  '.pnpm-store': 'pnpm content store',
  '.gradle': 'Gradle cache',
  '.m2': 'Maven repository cache',
  '.next': 'Next.js build cache',
  '.turbo': 'Turborepo cache',
  target: 'Rust/Java build output',
  build: 'Build output',
  dist: 'Build output',
  venv: 'Python virtual environment',
  '.venv': 'Python virtual environment',
  __pycache__: 'Python bytecode cache',
  deriveddata: 'Xcode derived data',
  '.idea': 'JetBrains IDE cache',
}

const DEVELOPER_CACHE_HINT =
  'Recognised developer cache — usually re-creatable, but review before deleting.'

/**
 * Classifies a node as a known developer-cache folder, or returns null.
 * Only directories qualify; matching is case-insensitive on the folder name.
 */
export function classifyDeveloperCache(node: Node): DeveloperCache | null {
  if (node.kind !== 'directory') return null
  const label = DEVELOPER_CACHE_FOLDERS[node.name.toLowerCase()]
  if (!label) return null
  return { label, hint: DEVELOPER_CACHE_HINT }
}

export function percentageOf(value: number, total: number): number {
  if (total <= 0) return 0
  return (value / total) * 100
}

export function getFileTypeBreakdown(nodeId: number | null, nodes: Record<number, Node>, limit = 6): FileTypeSummary[] {
  if (nodeId === null || !nodes[nodeId]) return []

  const totals = new Map<string, { apparentBytes: number; count: number }>()
  const stack = [...nodes[nodeId].children]

  while (stack.length > 0) {
    const current = nodes[stack.pop() as number]
    if (!current) continue

    if (current.kind === 'directory') {
      stack.push(...current.children)
      continue
    }

    if (current.kind !== 'file') continue

    const label = getFileTypeLabel(current.extension)
    const existing = totals.get(label) ?? { apparentBytes: 0, count: 0 }
    existing.apparentBytes += current.apparent_bytes
    existing.count += 1
    totals.set(label, existing)
  }

  const totalBytes = [...totals.values()].reduce((sum, item) => sum + item.apparentBytes, 0)
  return [...totals.entries()]
    .map(([label, item]) => ({
      label,
      apparentBytes: item.apparentBytes,
      count: item.count,
      percentage: percentageOf(item.apparentBytes, totalBytes),
    }))
    .sort((a, b) => b.apparentBytes - a.apparentBytes)
    .slice(0, limit)
}

function getFileTypeLabel(extension: string | null): string {
  if (!extension) return 'Other'
  const normalized = extension.toLowerCase()

  if (['jpg', 'jpeg', 'png', 'gif', 'webp', 'heic', 'tif', 'tiff', 'raw'].includes(normalized)) {
    return 'Images'
  }
  if (['mp4', 'mov', 'avi', 'mkv', 'webm', 'm4v'].includes(normalized)) {
    return 'Video'
  }
  if (['mp3', 'wav', 'aiff', 'flac', 'm4a', 'ogg'].includes(normalized)) {
    return 'Audio'
  }
  if (['zip', 'tar', 'gz', 'bz2', 'xz', '7z', 'rar'].includes(normalized)) {
    return 'Archives'
  }
  if (['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'md'].includes(normalized)) {
    return 'Documents'
  }
  if (['js', 'ts', 'svelte', 'rs', 'go', 'py', 'java', 'kt', 'swift', 'c', 'cpp', 'h', 'cs'].includes(normalized)) {
    return 'Code'
  }

  return 'Other'
}
