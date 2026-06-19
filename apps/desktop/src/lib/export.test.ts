import { describe, expect, it } from 'vitest'

import type { Node, ScanResult } from './api/types'
import { toCsv, toJson } from './export'

function node(overrides: Partial<Node>): Node {
  return {
    id: 0,
    parent_id: null,
    name: '',
    path: '',
    kind: 'file',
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

describe('export', () => {
  const nodes: Node[] = [
    node({ id: 0, name: 'root', path: '/root', kind: 'directory', apparent_bytes: 200, directory_count: 1 }),
    node({ id: 1, name: 'a,b.txt', path: '/root/a,b.txt', apparent_bytes: 50, file_count: 1, extension: 'txt' }),
  ]

  it('serialises a flat CSV with a header and percent-of-root', () => {
    const csv = toCsv(nodes, 200)
    const lines = csv.split('\n')
    expect(lines[0]).toBe('name,kind,path,apparent_bytes,physical_bytes,file_count,directory_count,percent_of_root')
    expect(lines).toHaveLength(3)
    // root row: 200/200 = 100.00%
    expect(lines[1]).toBe('root,directory,/root,200,,0,1,100.00')
    // field containing a comma is quoted; 50/200 = 25.00%
    expect(lines[2]).toBe('"a,b.txt",file,"/root/a,b.txt",50,,1,0,25.00')
  })

  it('serialises JSON that round-trips to the scan result', () => {
    const result: ScanResult = {
      scan_id: 'scan-1',
      root_id: 0,
      nodes,
      stats: { files_scanned: 1, directories_scanned: 1, apparent_bytes: 200, error_count: 0 },
      errors: [],
      status: 'completed',
    }
    expect(JSON.parse(toJson(result))).toEqual(result)
  })
})
