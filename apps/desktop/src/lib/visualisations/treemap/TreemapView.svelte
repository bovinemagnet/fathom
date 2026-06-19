<script lang="ts">
  import { onMount } from 'svelte'

  import type { Node } from '../../api/types'
  import { formatBytes } from '../../formatBytes'
  import { sizeOf } from '../../nodeAnalysis'
  import { scanStore } from '../../stores/scanStore'
  import { viewStore } from '../../stores/viewStore'
  import { layoutTreemap } from './layout'
  import { renderTreemap } from './render'
  import type { TreemapRect } from './types'

  export let rootNodeId: number | null = null

  let canvas: HTMLCanvasElement
  let rects: TreemapRect[] = []
  let hoveredRect: TreemapRect | null = null

  $: sizeMode = $viewStore.sizeMode
  $: childNodes = getChildNodes(rootNodeId, $scanStore.nodes)
  $: if (canvas) {
    childNodes
    $scanStore.selectedNodeId
    hoveredRect
    sizeMode
    render()
  }

  onMount(() => {
    render()
  })

  function getChildNodes(targetRootId: number | null, nodes: Record<number, Node>): Node[] {
    if (targetRootId === null) return []
    const root = nodes[targetRootId]
    if (!root) return []
    return root.children.map((childId) => nodes[childId]).filter(Boolean)
  }

  function render() {
    if (!canvas) return
    rects = layoutTreemap(childNodes, canvas.width, canvas.height, sizeMode)
    renderTreemap(canvas, rects, $scanStore.selectedNodeId, hoveredRect?.node.id ?? null, sizeMode)
  }

  function localPoint(event: MouseEvent) {
    const bounds = canvas.getBoundingClientRect()
    return {
      x: ((event.clientX - bounds.left) / bounds.width) * canvas.width,
      y: ((event.clientY - bounds.top) / bounds.height) * canvas.height,
    }
  }

  function hitTest(event: MouseEvent): TreemapRect | null {
    const point = localPoint(event)
    return (
      rects.find(
        (rect) =>
          point.x >= rect.x &&
          point.x <= rect.x + rect.width &&
          point.y >= rect.y &&
          point.y <= rect.y + rect.height,
      ) ?? null
    )
  }

  function handleMove(event: MouseEvent) {
    hoveredRect = hitTest(event)
    canvas.style.cursor = hoveredRect ? 'pointer' : 'default'
    render()
  }

  function handleClick(event: MouseEvent) {
    const rect = hitTest(event)
    if (rect) {
      scanStore.selectNode(rect.node.id)
    }
  }

  function handleDoubleClick(event: MouseEvent) {
    const rect = hitTest(event)
    if (rect?.node.kind === 'directory') {
      viewStore.setSelectedRootNodeId(rect.node.id)
      scanStore.selectNode(rect.node.id)
    }
  }
</script>

<div class="treemap-view">
  <canvas
    bind:this={canvas}
    width="920"
    height="480"
    on:mousemove={handleMove}
    on:mouseleave={() => {
      hoveredRect = null
      render()
    }}
    on:click={handleClick}
    on:dblclick={handleDoubleClick}
  ></canvas>
  <p>{childNodes.length} top-level nodes · {formatBytes(childNodes.reduce((sum, node) => sum + sizeOf(node, sizeMode), 0))}</p>
</div>
