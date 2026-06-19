<script lang="ts">
  import { openPath, revealInFileManager } from '../api/tauri'
  import { formatBytes } from '../formatBytes'
  import { scanStore } from '../stores/scanStore'

  $: selectedNode = $scanStore.selectedNodeId !== null ? $scanStore.nodes[$scanStore.selectedNodeId] : null

  async function copyPath(path: string) {
    await navigator.clipboard.writeText(path)
  }
</script>

<section class="panel detail-panel">
  <h3>Details</h3>
  {#if selectedNode}
    <dl>
      <div><dt>Name</dt><dd>{selectedNode.name}</dd></div>
      <div><dt>Path</dt><dd class="path">{selectedNode.path}</dd></div>
      <div><dt>Kind</dt><dd>{selectedNode.kind}</dd></div>
      <div><dt>Apparent size</dt><dd>{formatBytes(selectedNode.apparent_bytes)}</dd></div>
      <div><dt>Physical size</dt><dd>{selectedNode.physical_bytes ?? '—'}</dd></div>
      <div><dt>Files</dt><dd>{selectedNode.file_count}</dd></div>
      <div><dt>Folders</dt><dd>{selectedNode.directory_count}</dd></div>
      <div><dt>Children</dt><dd>{selectedNode.child_count}</dd></div>
    </dl>

    <div class="actions">
      <button type="button" on:click={() => openPath(selectedNode.path)}>Open</button>
      <button type="button" class="secondary" on:click={() => revealInFileManager(selectedNode.path)}>Reveal</button>
      <button type="button" class="secondary" on:click={() => copyPath(selectedNode.path)}>Copy path</button>
    </div>
  {:else}
    <p>Select a node to inspect its details.</p>
  {/if}
</section>
