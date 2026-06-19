import { get } from 'svelte/store'
import { beforeEach, describe, expect, it } from 'vitest'

import { createViewStore, VIEW_STORAGE_KEY } from './viewStore'
import { createMemoryStorage } from './testStorage'

describe('viewStore', () => {
  let storage: Storage

  beforeEach(() => {
    storage = createMemoryStorage()
  })

  it('starts on list view', () => {
    const viewStore = createViewStore(storage)
    expect(get(viewStore).selectedView).toBe('list')
  })

  it('switches views', () => {
    const viewStore = createViewStore(storage)
    viewStore.setSelectedView('treemap')
    expect(get(viewStore).selectedView).toBe('treemap')
  })

  it('loads the last selected view and size mode from local storage', () => {
    storage.setItem(
      VIEW_STORAGE_KEY,
      JSON.stringify({
        selectedView: 'sunburst',
        sizeMode: 'apparent',
      }),
    )

    const viewStore = createViewStore(storage)
    expect(get(viewStore).selectedView).toBe('sunburst')
    expect(get(viewStore).sizeMode).toBe('apparent')
    expect(get(viewStore).selectedRootNodeId).toBeNull()
  })

  it('persists view and size mode changes without persisting scan-specific root context', () => {
    const viewStore = createViewStore(storage)
    viewStore.setSelectedView('treemap')
    viewStore.setSizeMode('physical')
    viewStore.setSelectedRootNodeId(42)

    expect(JSON.parse(storage.getItem(VIEW_STORAGE_KEY) ?? '{}')).toEqual({
      selectedView: 'treemap',
      sizeMode: 'physical',
    })
  })
})
