import { writable } from 'svelte/store'

export type ViewMode = 'treemap' | 'sunburst' | 'list'
export type SizeMode = 'apparent' | 'physical'

type ViewState = {
  selectedView: ViewMode
  sizeMode: SizeMode
  selectedRootNodeId: number | null
}

const initialState: ViewState = {
  selectedView: 'list',
  sizeMode: 'apparent',
  selectedRootNodeId: null,
}

function createViewStore() {
  const { subscribe, set, update } = writable<ViewState>(initialState)

  return {
    subscribe,
    reset: () => set(initialState),
    setSelectedView: (selectedView: ViewMode) => update((state) => ({ ...state, selectedView })),
    setSelectedRootNodeId: (selectedRootNodeId: number | null) =>
      update((state) => ({ ...state, selectedRootNodeId })),
    setSizeMode: (sizeMode: SizeMode) => update((state) => ({ ...state, sizeMode })),
  }
}

export const viewStore = createViewStore()
