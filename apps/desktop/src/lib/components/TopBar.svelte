<script lang="ts">
  import { getBreadcrumbs } from '../nodeAnalysis'
  import { scanStore } from '../stores/scanStore'
  import { viewStore } from '../stores/viewStore'
  import ViewSwitcher from './ViewSwitcher.svelte'

  $: currentRootId = $viewStore.selectedRootNodeId ?? $scanStore.rootNodeId
  $: currentRoot = currentRootId !== null ? $scanStore.nodes[currentRootId] : null
  $: breadcrumbs = getBreadcrumbs(currentRootId, $scanStore.nodes)
  $: scanRoot = $scanStore.rootNodeId !== null ? $scanStore.nodes[$scanStore.rootNodeId] : null
  $: physicalAvailable = scanRoot?.physical_bytes !== null && scanRoot?.physical_bytes !== undefined

  function navigateTo(nodeId: number) {
    viewStore.setSelectedRootNodeId(nodeId)
    scanStore.selectNode(nodeId)
  }
</script>

<header class="top-bar panel">
  <div>
    <p class="eyebrow">Current scan</p>
    <h2>{currentRoot?.path ?? 'No scan yet'}</h2>
    {#if breadcrumbs.length > 0}
      <nav class="breadcrumbs" aria-label="Breadcrumb">
        {#each breadcrumbs as node, index}
          <button type="button" class:selected={node.id === currentRootId} on:click={() => navigateTo(node.id)}>
            {index === 0 ? node.path : node.name}
          </button>
        {/each}
      </nav>
    {/if}
  </div>

  <div class="top-bar-actions">
    <ViewSwitcher />
    <div class="size-switcher" aria-label="Size mode">
      <button
        type="button"
        class:selected={$viewStore.sizeMode === 'apparent'}
        on:click={() => viewStore.setSizeMode('apparent')}
      >
        Apparent
      </button>
      <button
        type="button"
        class:selected={$viewStore.sizeMode === 'physical'}
        on:click={() => viewStore.setSizeMode('physical')}
        disabled={!physicalAvailable}
        title={physicalAvailable
          ? 'Show allocated-on-disk size'
          : 'Enable "Calculate disk usage" in Settings, then rescan.'}
      >
        Disk usage
      </button>
    </div>
    <button type="button" class="secondary" on:click={() => scanStore.refreshSnapshot()} disabled={!$scanStore.activeScanId}>
      Refresh
    </button>
    <button type="button" class="secondary" on:click={() => scanStore.rescanCurrent()} disabled={!$scanStore.currentRequest || $scanStore.status === 'running'}>
      Rescan
    </button>
    <button type="button" class="secondary" on:click={() => scanStore.cancelScan()} disabled={!$scanStore.activeScanId || $scanStore.status !== 'running'}>
      Cancel
    </button>
  </div>
</header>
