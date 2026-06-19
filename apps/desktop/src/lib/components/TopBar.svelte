<script lang="ts">
  import { exportScan } from '../api/tauri'
  import { formatBytes } from '../formatBytes'
  import { getBreadcrumbs, searchNodes } from '../nodeAnalysis'
  import { toCsv, toJson } from '../export'
  import type { Node } from '../api/types'
  import { historyStore } from '../stores/historyStore'
  import { scanStore } from '../stores/scanStore'
  import { viewStore } from '../stores/viewStore'
  import ViewSwitcher from './ViewSwitcher.svelte'

  let searchQuery = ''
  let exportError: string | null = null

  function baseName(path: string): string {
    const trimmed = path.replace(/[/\\]+$/, '')
    const segment = trimmed.split(/[/\\]/).pop() || 'scan'
    return segment.replace(/[^a-z0-9._-]+/gi, '-') || 'scan'
  }

  async function exportAs(format: 'json' | 'csv') {
    exportError = null
    const result = $scanStore.lastResult
    if (!result) return
    const root = result.nodes.find((node) => node.id === result.root_id)
    const name = `fathom-${baseName(root?.path ?? 'scan')}.${format}`
    const contents = format === 'json' ? toJson(result) : toCsv(result.nodes, root?.apparent_bytes ?? 0)
    try {
      await exportScan(name, contents)
    } catch (error) {
      exportError = error instanceof Error ? error.message : String(error)
    }
  }

  $: currentRootId = $viewStore.selectedRootNodeId ?? $scanStore.rootNodeId
  $: currentRoot = currentRootId !== null ? $scanStore.nodes[currentRootId] : null
  $: breadcrumbs = getBreadcrumbs(currentRootId, $scanStore.nodes)
  $: scanRoot = $scanStore.rootNodeId !== null ? $scanStore.nodes[$scanStore.rootNodeId] : null
  $: physicalAvailable = scanRoot?.physical_bytes !== null && scanRoot?.physical_bytes !== undefined
  $: searchResults = searchQuery.trim() ? searchNodes(searchQuery, $scanStore.nodes, 12) : []

  function navigateTo(nodeId: number) {
    viewStore.setSelectedRootNodeId(nodeId)
    scanStore.selectNode(nodeId)
  }

  function goToResult(node: Node) {
    // Drill the view to the match's parent so the node is visible, then select it.
    viewStore.setSelectedRootNodeId(node.parent_id ?? node.id)
    scanStore.selectNode(node.id)
    searchQuery = ''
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
    <div class="search-box">
      <input
        type="search"
        bind:value={searchQuery}
        placeholder="Search this scan…"
        aria-label="Search this scan"
        disabled={$scanStore.rootNodeId === null}
      />
      {#if searchResults.length > 0}
        <ul class="search-results">
          {#each searchResults as result}
            <li>
              <button type="button" on:click={() => goToResult(result)}>
                <span class="search-name">{result.name}</span>
                <span class="search-size">{formatBytes(result.apparent_bytes)}</span>
                <span class="search-path">{result.path}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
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
    <button type="button" class="secondary" on:click={() => exportAs('json')} disabled={!$scanStore.lastResult}>
      Export JSON
    </button>
    <button type="button" class="secondary" on:click={() => exportAs('csv')} disabled={!$scanStore.lastResult}>
      Export CSV
    </button>
    <button
      type="button"
      class="secondary"
      on:click={() => $scanStore.lastResult && historyStore.save($scanStore.lastResult)}
      disabled={!$scanStore.lastResult}
    >
      Save scan
    </button>
  </div>
  {#if exportError}
    <p class="error-text">{exportError}</p>
  {/if}
</header>
