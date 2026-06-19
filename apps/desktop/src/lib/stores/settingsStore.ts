import { writable } from 'svelte/store'

export const SETTINGS_STORAGE_KEY = 'fathom.settings'

export type SettingsState = {
  theme: 'system' | 'dark' | 'light'
  defaultView: 'list' | 'treemap' | 'sunburst'
  followSymlinks: boolean
  includeHidden: boolean
  stayOnSameFilesystem: boolean
  calculatePhysicalSize: boolean
  reducedMotion: boolean
}

const initialState: SettingsState = {
  theme: 'dark',
  defaultView: 'list',
  followSymlinks: false,
  includeHidden: true,
  stayOnSameFilesystem: false,
  calculatePhysicalSize: true,
  reducedMotion: false,
}

export function createSettingsStore(storage: Storage | null = getBrowserStorage()) {
  const { subscribe, update } = writable(loadSettings(storage))

  return {
    subscribe,
    updateSetting: <K extends keyof SettingsState>(key: K, value: SettingsState[K]) =>
      update((state) => {
        const next = { ...state, [key]: value }
        saveSettings(storage, next)
        return next
      }),
  }
}

export const settingsStore = createSettingsStore()

function loadSettings(storage: Storage | null): SettingsState {
  if (!storage) return initialState

  try {
    const raw = storage.getItem(SETTINGS_STORAGE_KEY)
    if (!raw) return initialState

    const parsed = JSON.parse(raw) as Partial<SettingsState>
    return {
      theme: isTheme(parsed.theme) ? parsed.theme : initialState.theme,
      defaultView: isView(parsed.defaultView) ? parsed.defaultView : initialState.defaultView,
      followSymlinks:
        typeof parsed.followSymlinks === 'boolean' ? parsed.followSymlinks : initialState.followSymlinks,
      includeHidden: typeof parsed.includeHidden === 'boolean' ? parsed.includeHidden : initialState.includeHidden,
      stayOnSameFilesystem:
        typeof parsed.stayOnSameFilesystem === 'boolean'
          ? parsed.stayOnSameFilesystem
          : initialState.stayOnSameFilesystem,
      calculatePhysicalSize:
        typeof parsed.calculatePhysicalSize === 'boolean'
          ? parsed.calculatePhysicalSize
          : initialState.calculatePhysicalSize,
      reducedMotion:
        typeof parsed.reducedMotion === 'boolean' ? parsed.reducedMotion : initialState.reducedMotion,
    }
  } catch {
    return initialState
  }
}

function saveSettings(storage: Storage | null, state: SettingsState) {
  storage?.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(state))
}

function getBrowserStorage(): Storage | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

function isTheme(value: unknown): value is SettingsState['theme'] {
  return value === 'system' || value === 'dark' || value === 'light'
}

function isView(value: unknown): value is SettingsState['defaultView'] {
  return value === 'list' || value === 'treemap' || value === 'sunburst'
}
