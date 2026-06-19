<script lang="ts">
  import type { Node } from '../../api/types'
  import { formatBytes } from '../../formatBytes'
  import { scanStore } from '../../stores/scanStore'

  export let rootNodeId: number | null = null

  $: rows = getRows(rootNodeId, $scanStore.nodes)

  function getRows(targetRootId: number | null, nodes: Record<number, Node>): Node[] {
    if (targetRootId === null) return []
    const root = nodes[targetRootId]
    if (!root) return []
    return root.children
      .map((childId) => nodes[childId])
      .filter(Boolean)
      .sort((a, b) => b.apparent_bytes - a.apparent_bytes)
  }
</script>

<div class="list-view">
  <table>
    <thead>
      <tr>
        <th>Name</th>
        <th>Kind</th>
        <th>Apparent size</th>
        <th>Files</th>
        <th>Folders</th>
        <th>Path</th>
      </tr>
    </thead>
    <tbody>
      {#if rows.length === 0}
        <tr>
          <td colspan="6">Scan results will appear here.</td>
        </tr>
      {:else}
        {#each rows as node}
          <tr on:click={() => scanStore.selectNode(node.id)}>
            <td>{node.name}</td>
            <td>{node.kind}</td>
            <td>{formatBytes(node.apparent_bytes)}</td>
            <td>{node.file_count}</td>
            <td>{node.directory_count}</td>
            <td class="path">{node.path}</td>
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
</div>
