import { writable } from 'svelte/store'

export type AppPanel = 'main' | 'settings'

export type UiState = {
  panel: AppPanel
}

const initialState: UiState = {
  panel: 'main',
}

export function createUiStore() {
  const { subscribe, set } = writable<UiState>(initialState)

  return {
    subscribe,
    showSettings: () => set({ panel: 'settings' }),
    showMain: () => set({ panel: 'main' }),
  }
}

export const uiStore = createUiStore()
