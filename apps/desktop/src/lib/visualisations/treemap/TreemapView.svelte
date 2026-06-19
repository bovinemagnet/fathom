<script lang="ts">
  import { onMount } from 'svelte'

  import type { Node } from '../../api/types'
  import { formatBytes } from '../../formatBytes'
  import { scanStore } from '../../stores/scanStore'
  import { layoutTreemap } from './layout'
  import { renderTreemap } from './render'

  export let rootNodeId: number | null = null

  let canvas: HTMLCanvasElement

  $: childNodes = getChildNodes(rootNodeId, $scanStore.nodes)
  $: if (canvas) {
    const rects = layoutTreemap(childNodes, canvas.width, canvas.height)
    renderTreemap(canvas, rects)
  }

  onMount(() => {
    if (canvas) {
      const rects = layoutTreemap(childNodes, canvas.width, canvas.height)
      renderTreemap(canvas, rects)
    }
  })

  function getChildNodes(targetRootId: number | null, nodes: Record<number, Node>): Node[] {
    if (targetRootId === null) return []
    const root = nodes[targetRootId]
    if (!root) return []
    return root.children.map((childId) => nodes[childId]).filter(Boolean)
  }
</script>

<div class="treemap-view">
  <canvas bind:this={canvas} width="920" height="480"></canvas>
  <p>{childNodes.length} top-level nodes · {formatBytes(childNodes.reduce((sum, node) => sum + node.apparent_bytes, 0))}</p>
</div>
