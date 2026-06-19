import { get } from 'svelte/store'
import { describe, expect, it } from 'vitest'

import { scanStore } from './scanStore'

describe('scanStore', () => {
  it('starts empty', () => {
    const state = get(scanStore)
    expect(state.status).toBe('idle')
    expect(state.rootNodeId).toBeNull()
    expect(Object.keys(state.nodes)).toHaveLength(0)
  })
})
