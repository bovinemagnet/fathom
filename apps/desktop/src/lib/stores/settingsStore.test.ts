import { get } from 'svelte/store'
import { beforeEach, describe, expect, it } from 'vitest'

import { createSettingsStore, SETTINGS_STORAGE_KEY } from './settingsStore'
import { createMemoryStorage } from './testStorage'

describe('settingsStore', () => {
  let storage: Storage

  beforeEach(() => {
    storage = createMemoryStorage()
  })

  it('starts with MVP-safe defaults', () => {
    const settingsStore = createSettingsStore(storage)

    expect(get(settingsStore)).toEqual({
      theme: 'dark',
      defaultView: 'list',
      followSymlinks: false,
      includeHidden: true,
      stayOnSameFilesystem: false,
      calculatePhysicalSize: true,
      reducedMotion: false,
    })
  })

  it('loads saved scan preferences from local storage', () => {
    storage.setItem(
      SETTINGS_STORAGE_KEY,
      JSON.stringify({
        theme: 'dark',
        defaultView: 'treemap',
        followSymlinks: true,
        includeHidden: false,
      }),
    )

    const settingsStore = createSettingsStore(storage)

    expect(get(settingsStore).defaultView).toBe('treemap')
    expect(get(settingsStore).followSymlinks).toBe(true)
    expect(get(settingsStore).includeHidden).toBe(false)
  })

  it('persists updated preferences', () => {
    const settingsStore = createSettingsStore(storage)

    settingsStore.updateSetting('followSymlinks', true)
    settingsStore.updateSetting('includeHidden', false)

    expect(JSON.parse(storage.getItem(SETTINGS_STORAGE_KEY) ?? '{}')).toMatchObject({
      followSymlinks: true,
      includeHidden: false,
    })
  })
})
