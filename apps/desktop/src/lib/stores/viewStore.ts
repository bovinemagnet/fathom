import { writable } from 'svelte/store'

export const VIEW_STORAGE_KEY = 'fathom.view'

export type ViewMode = 'treemap' | 'sunburst' | 'list'
export type SizeMode = 'apparent' | 'physical'

export type ViewState = {
  selectedView: ViewMode
  sizeMode: SizeMode
  selectedRootNodeId: number | null
}

const initialState: ViewState = {
  selectedView: 'list',
  sizeMode: 'apparent',
  selectedRootNodeId: null,
}

type PersistedViewState = Pick<ViewState, 'selectedView' | 'sizeMode'>

export function createViewStore(storage: Storage | null = getBrowserStorage()) {
  const { subscribe, set, update } = writable<ViewState>(loadViewState(storage))

  return {
    subscribe,
    reset: () => {
      saveViewState(storage, initialState)
      set(initialState)
    },
    setSelectedView: (selectedView: ViewMode) =>
      update((state) => {
        const next = { ...state, selectedView }
        saveViewState(storage, next)
        return next
      }),
    setSelectedRootNodeId: (selectedRootNodeId: number | null) =>
      update((state) => ({ ...state, selectedRootNodeId })),
    setSizeMode: (sizeMode: SizeMode) =>
      update((state) => {
        const next = { ...state, sizeMode }
        saveViewState(storage, next)
        return next
      }),
  }
}

export const viewStore = createViewStore()

function loadViewState(storage: Storage | null): ViewState {
  if (!storage) return initialState

  try {
    const raw = storage.getItem(VIEW_STORAGE_KEY)
    if (!raw) return initialState

    const parsed = JSON.parse(raw) as Partial<PersistedViewState>
    return {
      selectedView: isViewMode(parsed.selectedView) ? parsed.selectedView : initialState.selectedView,
      sizeMode: isSizeMode(parsed.sizeMode) ? parsed.sizeMode : initialState.sizeMode,
      selectedRootNodeId: null,
    }
  } catch {
    return initialState
  }
}

function saveViewState(storage: Storage | null, state: ViewState) {
  const persisted: PersistedViewState = {
    selectedView: state.selectedView,
    sizeMode: state.sizeMode,
  }
  storage?.setItem(VIEW_STORAGE_KEY, JSON.stringify(persisted))
}

function getBrowserStorage(): Storage | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

function isViewMode(value: unknown): value is ViewMode {
  return value === 'treemap' || value === 'sunburst' || value === 'list'
}

function isSizeMode(value: unknown): value is SizeMode {
  return value === 'apparent' || value === 'physical'
}
