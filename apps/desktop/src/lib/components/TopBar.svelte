<script lang="ts">
  import { scanStore } from '../stores/scanStore'
  import ViewSwitcher from './ViewSwitcher.svelte'
</script>

<header class="top-bar panel">
  <div>
    <p class="eyebrow">Current scan</p>
    <h2>{$scanStore.rootNodeId !== null ? $scanStore.nodes[$scanStore.rootNodeId]?.path : 'No scan yet'}</h2>
  </div>

  <div class="top-bar-actions">
    <ViewSwitcher />
    <button type="button" class="secondary" on:click={() => scanStore.cancelScan()} disabled={!$scanStore.activeScanId || $scanStore.status !== 'running'}>
      Cancel
    </button>
  </div>
</header>
