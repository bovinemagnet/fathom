import type { Node, ScanResult } from './api/types'
import { percentageOf } from './nodeAnalysis'

const CSV_COLUMNS = [
  'name',
  'kind',
  'path',
  'apparent_bytes',
  'physical_bytes',
  'file_count',
  'directory_count',
  'percent_of_root',
] as const

/** Escapes a CSV field, quoting it when it contains a comma, quote, or newline. */
function csvEscape(field: string): string {
  if (/[",\r\n]/.test(field)) {
    return `"${field.replace(/"/g, '""')}"`
  }
  return field
}

/** Serialises nodes as a flat CSV with a header row and percent-of-root column. */
export function toCsv(nodes: Node[], rootBytes: number): string {
  const rows = nodes.map((node) =>
    [
      node.name,
      node.kind,
      node.path,
      String(node.apparent_bytes),
      node.physical_bytes === null ? '' : String(node.physical_bytes),
      String(node.file_count),
      String(node.directory_count),
      percentageOf(node.apparent_bytes, rootBytes).toFixed(2),
    ]
      .map(csvEscape)
      .join(','),
  )
  return [CSV_COLUMNS.join(','), ...rows].join('\n')
}

/** Serialises the full scan result as pretty-printed JSON. */
export function toJson(result: ScanResult): string {
  return JSON.stringify(result, null, 2)
}
