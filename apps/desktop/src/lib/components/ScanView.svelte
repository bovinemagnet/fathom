<script lang="ts">
  import { scanStore } from '../stores/scanStore'
  import { viewStore } from '../stores/viewStore'
  import DetailPanel from './DetailPanel.svelte'
  import ErrorPanel from './ErrorPanel.svelte'
  import StatusBar from './StatusBar.svelte'
  import TopBar from './TopBar.svelte'
  import ListView from '../visualisations/list/ListView.svelte'
  import TreemapView from '../visualisations/treemap/TreemapView.svelte'
  import SunburstView from '../visualisations/sunburst/SunburstView.svelte'

  $: currentRootId = $viewStore.selectedRootNodeId ?? $scanStore.rootNodeId
</script>

<section class="scan-layout">
  <TopBar />
  <div class="scan-body">
    <div class="panel visual-panel">
      {#if $viewStore.selectedView === 'treemap'}
        <TreemapView rootNodeId={currentRootId} />
      {:else if $viewStore.selectedView === 'sunburst'}
        <SunburstView rootNodeId={currentRootId} />
      {:else}
        <ListView rootNodeId={currentRootId} />
      {/if}
    </div>

    <div class="side-panels">
      <DetailPanel />
      <ErrorPanel />
    </div>
  </div>
  <StatusBar />
</section>
