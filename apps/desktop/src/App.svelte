<script lang="ts">
  import { onMount } from 'svelte'

  import HomeScreen from './lib/components/HomeScreen.svelte'
  import ScanView from './lib/components/ScanView.svelte'
  import Sidebar from './lib/components/Sidebar.svelte'
  import { scanStore } from './lib/stores/scanStore'
  import { viewStore } from './lib/stores/viewStore'

  onMount(async () => {
    await scanStore.initialize()
    viewStore.setSelectedView('list')
  })
</script>

<div class="app-shell">
  <Sidebar />
  <main>
    {#if $scanStore.rootNodeId === null && $scanStore.status === 'idle'}
      <HomeScreen />
    {:else}
      <ScanView />
    {/if}
  </main>
</div>
