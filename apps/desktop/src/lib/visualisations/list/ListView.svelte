<script lang="ts">
  import { revealInFileManager } from '../../api/tauri'
  import { formatBytes } from '../../formatBytes'
  import {
    classifyDeveloperCache,
    filterNodes,
    getNodeChildren,
    percentageOf,
    sizeOf,
    sortNodes,
    type SortDirection,
    type SortKey,
  } from '../../nodeAnalysis'
  import { scanStore } from '../../stores/scanStore'
  import { viewStore } from '../../stores/viewStore'

  export let rootNodeId: number | null = null

  let query = ''
  let sortKey: SortKey = 'apparent_bytes'
  let sortDirection: SortDirection = 'desc'

  $: sizeMode = $viewStore.sizeMode
  $: rootNode = rootNodeId !== null ? $scanStore.nodes[rootNodeId] : null
  $: rows = sortNodes(filterNodes(getNodeChildren(rootNodeId, $scanStore.nodes), query), sortKey, sortDirection, sizeMode)

  function setSort(nextSortKey: SortKey) {
    if (sortKey === nextSortKey) {
      sortDirection = sortDirection === 'asc' ? 'desc' : 'asc'
    } else {
      sortKey = nextSortKey
      sortDirection = nextSortKey === 'name' || nextSortKey === 'kind' ? 'asc' : 'desc'
    }
  }

  function drillInto(nodeId: number) {
    const node = $scanStore.nodes[nodeId]
    if (node?.kind !== 'directory') return
    viewStore.setSelectedRootNodeId(nodeId)
    scanStore.selectNode(nodeId)
  }

  function sortLabel(key: SortKey) {
    if (sortKey !== key) return ''
    return sortDirection === 'asc' ? ' asc' : ' desc'
  }
</script>

<div class="list-view">
  <div class="list-toolbar">
    <input bind:value={query} placeholder="Filter current folder" aria-label="Filter current folder" />
    <span>{rows.length.toLocaleString()} items</span>
  </div>
  <table>
    <thead>
      <tr>
        <th><button type="button" on:click={() => setSort('name')}>Name{sortLabel('name')}</button></th>
        <th><button type="button" on:click={() => setSort('kind')}>Type{sortLabel('kind')}</button></th>
        <th><button type="button" on:click={() => setSort('apparent_bytes')}>{sizeMode === 'physical' ? 'Disk' : 'Size'}{sortLabel('apparent_bytes')}</button></th>
        <th>Percent</th>
        <th><button type="button" on:click={() => setSort('file_count')}>Files{sortLabel('file_count')}</button></th>
        <th><button type="button" on:click={() => setSort('directory_count')}>Folders{sortLabel('directory_count')}</button></th>
        <th><button type="button" on:click={() => setSort('modified_at')}>Modified{sortLabel('modified_at')}</button></th>
        <th>Path</th>
        <th>Actions</th>
      </tr>
    </thead>
    <tbody>
      {#if rows.length === 0}
        <tr>
          <td colspan="9">Scan results will appear here.</td>
        </tr>
      {:else}
        {#each rows as node}
          <tr
            class:selected={$scanStore.selectedNodeId === node.id}
            on:click={() => scanStore.selectNode(node.id)}
            on:dblclick={() => drillInto(node.id)}
          >
            <td>
              {node.name}
              {#if classifyDeveloperCache(node)}
                {@const cache = classifyDeveloperCache(node)}
                <span class="badge" title={cache?.hint}>{cache?.label}</span>
              {/if}
            </td>
            <td>{node.kind}</td>
            <td>{formatBytes(sizeOf(node, sizeMode))}</td>
            <td>{percentageOf(sizeOf(node, sizeMode), rootNode ? sizeOf(rootNode, sizeMode) : 0).toFixed(1)}%</td>
            <td>{node.file_count}</td>
            <td>{node.directory_count}</td>
            <td>{node.modified_at ? new Date(node.modified_at * 1000).toLocaleDateString() : '—'}</td>
            <td class="path">{node.path}</td>
            <td>
              <button type="button" class="secondary table-action" on:click|stopPropagation={() => revealInFileManager(node.path)}>
                Reveal
              </button>
            </td>
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
</div>
