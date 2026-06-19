<script lang="ts">
  import { openPath, revealInFileManager } from '../api/tauri'
  import { formatBytes } from '../formatBytes'
  import { classifyDeveloperCache, getFileTypeBreakdown, getLargestChildren, percentageOf, sizeOf } from '../nodeAnalysis'
  import { scanStore } from '../stores/scanStore'
  import { viewStore } from '../stores/viewStore'

  $: sizeMode = $viewStore.sizeMode
  $: selectedNode = $scanStore.selectedNodeId !== null ? $scanStore.nodes[$scanStore.selectedNodeId] : null
  $: rootNode = $scanStore.rootNodeId !== null ? $scanStore.nodes[$scanStore.rootNodeId] : null
  $: parentNode = selectedNode?.parent_id !== null && selectedNode?.parent_id !== undefined
    ? $scanStore.nodes[selectedNode.parent_id]
    : null
  $: largestChildren = selectedNode ? getLargestChildren(selectedNode.id, $scanStore.nodes, 6, sizeMode) : []
  $: fileTypes = selectedNode ? getFileTypeBreakdown(selectedNode.id, $scanStore.nodes, 6) : []
  $: developerCache = selectedNode ? classifyDeveloperCache(selectedNode) : null

  async function copyPath(path: string) {
    await navigator.clipboard.writeText(path)
  }
</script>

<section class="panel detail-panel">
  <h3>Details</h3>
  {#if selectedNode}
    {#if developerCache}
      <div class="cache-badge" title={developerCache.hint}>
        <span class="badge">Dev cache</span>
        <span>{developerCache.label} — {developerCache.hint}</span>
      </div>
    {/if}
    <dl>
      <div><dt>Name</dt><dd>{selectedNode.name}</dd></div>
      <div><dt>Path</dt><dd class="path">{selectedNode.path}</dd></div>
      <div><dt>Kind</dt><dd>{selectedNode.kind}</dd></div>
      <div><dt>Apparent size</dt><dd>{formatBytes(selectedNode.apparent_bytes)}</dd></div>
      <div><dt>Physical size</dt><dd>{selectedNode.physical_bytes === null ? '—' : formatBytes(selectedNode.physical_bytes)}</dd></div>
      <div><dt>Files</dt><dd>{selectedNode.file_count}</dd></div>
      <div><dt>Folders</dt><dd>{selectedNode.directory_count}</dd></div>
      <div><dt>Children</dt><dd>{selectedNode.child_count}</dd></div>
      <div>
        <dt>Of parent</dt>
        <dd>{percentageOf(sizeOf(selectedNode, sizeMode), parentNode ? sizeOf(parentNode, sizeMode) : 0).toFixed(1)}%</dd>
      </div>
      <div>
        <dt>Of scan</dt>
        <dd>{percentageOf(sizeOf(selectedNode, sizeMode), rootNode ? sizeOf(rootNode, sizeMode) : 0).toFixed(1)}%</dd>
      </div>
    </dl>

    {#if largestChildren.length > 0}
      <section class="summary-section">
        <h4>Largest children</h4>
        <ol>
          {#each largestChildren as child}
            <li>
              <button type="button" class="summary-row" on:click={() => scanStore.selectNode(child.id)}>
                <span>{child.name}</span>
                <strong>{formatBytes(sizeOf(child, sizeMode))}</strong>
              </button>
            </li>
          {/each}
        </ol>
      </section>
    {/if}

    {#if fileTypes.length > 0}
      <section class="summary-section">
        <h4>File types</h4>
        <ol>
          {#each fileTypes as item}
            <li>
              <div class="summary-row">
                <span>{item.label} · {item.count}</span>
                <strong>{formatBytes(item.apparentBytes)} · {item.percentage.toFixed(1)}%</strong>
              </div>
            </li>
          {/each}
        </ol>
      </section>
    {/if}

    <div class="actions">
      <button type="button" on:click={() => openPath(selectedNode.path)}>Open</button>
      <button type="button" class="secondary" on:click={() => revealInFileManager(selectedNode.path)}>Reveal</button>
      <button type="button" class="secondary" on:click={() => copyPath(selectedNode.path)}>Copy path</button>
    </div>
  {:else}
    <p>Select a node to inspect its details.</p>
  {/if}
</section>
