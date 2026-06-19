<script lang="ts">
  import { onMount } from 'svelte'

  import HomeScreen from './lib/components/HomeScreen.svelte'
  import ScanView from './lib/components/ScanView.svelte'
  import SettingsPanel from './lib/components/SettingsPanel.svelte'
  import Sidebar from './lib/components/Sidebar.svelte'
  import { scanStore } from './lib/stores/scanStore'
  import { settingsStore } from './lib/stores/settingsStore'
  import { uiStore } from './lib/stores/uiStore'
  import { viewStore, VIEW_STORAGE_KEY } from './lib/stores/viewStore'

  let mediaQuery: MediaQueryList | null = null

  function applyAppearance(theme: 'system' | 'dark' | 'light', reducedMotion: boolean) {
    if (typeof document === 'undefined') return
    const root = document.documentElement
    const resolved =
      theme === 'system'
        ? mediaQuery?.matches
          ? 'light'
          : 'dark'
        : theme
    root.dataset.theme = resolved
    root.dataset.motion = reducedMotion ? 'reduced' : 'full'
  }

  $: applyAppearance($settingsStore.theme, $settingsStore.reducedMotion)

  onMount(async () => {
    if (typeof window !== 'undefined' && window.matchMedia) {
      mediaQuery = window.matchMedia('(prefers-color-scheme: light)')
      mediaQuery.addEventListener('change', () =>
        applyAppearance($settingsStore.theme, $settingsStore.reducedMotion),
      )
      applyAppearance($settingsStore.theme, $settingsStore.reducedMotion)
    }

    // Seed the active view from the default-view setting on first run only;
    // afterwards the user's last-selected view is remembered by viewStore.
    if (typeof window !== 'undefined' && !window.localStorage.getItem(VIEW_STORAGE_KEY)) {
      viewStore.setSelectedView($settingsStore.defaultView)
    }

    await scanStore.initialize()
  })
</script>

<div class="app-shell">
  <Sidebar />
  <main>
    {#if $uiStore.panel === 'settings'}
      <SettingsPanel />
    {:else if $scanStore.rootNodeId === null && $scanStore.status === 'idle'}
      <HomeScreen />
    {:else}
      <ScanView />
    {/if}
  </main>
</div>
