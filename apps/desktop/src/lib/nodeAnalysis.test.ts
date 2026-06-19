import { describe, expect, it } from 'vitest'

import type { Node } from './api/types'
import {
  filterNodes,
  getBreadcrumbs,
  getFileTypeBreakdown,
  getLargestChildren,
  percentageOf,
  sortNodes,
} from './nodeAnalysis'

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

describe('nodeAnalysis', () => {
  const nodes: Record<number, Node> = {
    1: node({
      id: 1,
      name: 'root',
      path: '/root',
      kind: 'directory',
      apparent_bytes: 300,
      children: [2, 3, 4],
    }),
    2: node({
      id: 2,
      parent_id: 1,
      name: 'src',
      path: '/root/src',
      kind: 'directory',
      apparent_bytes: 120,
      children: [5],
    }),
    3: node({
      id: 3,
      parent_id: 1,
      name: 'movie.mp4',
      path: '/root/movie.mp4',
      apparent_bytes: 150,
      extension: 'mp4',
    }),
    4: node({
      id: 4,
      parent_id: 1,
      name: 'readme.md',
      path: '/root/readme.md',
      apparent_bytes: 30,
      extension: 'md',
    }),
    5: node({
      id: 5,
      parent_id: 2,
      name: 'main.ts',
      path: '/root/src/main.ts',
      apparent_bytes: 120,
      extension: 'ts',
    }),
  }

  it('builds breadcrumbs from root to selected node', () => {
    expect(getBreadcrumbs(5, nodes).map((item) => item.name)).toEqual(['root', 'src', 'main.ts'])
  })

  it('sorts and filters nodes', () => {
    expect(sortNodes([nodes[4], nodes[3]], 'apparent_bytes', 'desc').map((item) => item.id)).toEqual([3, 4])
    expect(filterNodes([nodes[2], nodes[3]], 'movie').map((item) => item.id)).toEqual([3])
  })

  it('returns largest children and percentages', () => {
    expect(getLargestChildren(1, nodes, 2).map((item) => item.id)).toEqual([3, 2])
    expect(percentageOf(30, 300)).toBe(10)
  })

  it('groups file type summaries recursively', () => {
    expect(getFileTypeBreakdown(1, nodes).map((item) => item.label)).toEqual(['Video', 'Code', 'Documents'])
  })
})
