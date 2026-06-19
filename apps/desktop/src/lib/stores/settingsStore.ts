import { writable } from 'svelte/store'

type SettingsState = {
  theme: 'dark'
  defaultView: 'list' | 'treemap' | 'sunburst'
  followSymlinks: boolean
  includeHidden: boolean
}

const initialState: SettingsState = {
  theme: 'dark',
  defaultView: 'list',
  followSymlinks: false,
  includeHidden: true,
}

function createSettingsStore() {
  const { subscribe, update } = writable(initialState)

  return {
    subscribe,
    updateSetting: <K extends keyof SettingsState>(key: K, value: SettingsState[K]) =>
      update((state) => ({ ...state, [key]: value })),
  }
}

export const settingsStore = createSettingsStore()
