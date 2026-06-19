import { get } from 'svelte/store'
import { describe, expect, it } from 'vitest'

import { viewStore } from './viewStore'

describe('viewStore', () => {
  it('starts on list view', () => {
    viewStore.reset()
    expect(get(viewStore).selectedView).toBe('list')
  })

  it('switches views', () => {
    viewStore.reset()
    viewStore.setSelectedView('treemap')
    expect(get(viewStore).selectedView).toBe('treemap')
  })
})
