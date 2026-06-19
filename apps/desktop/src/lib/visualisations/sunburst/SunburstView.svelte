<script lang="ts">
  import { onMount } from 'svelte'

  import { formatBytes } from '../../formatBytes'
  import { sizeOf } from '../../nodeAnalysis'
  import { scanStore } from '../../stores/scanStore'
  import { viewStore } from '../../stores/viewStore'
  import { hitTestSunburst, layoutSunburst } from './layout'
  import { renderSunburst } from './render'
  import type { SunburstArc } from './types'

  export let rootNodeId: number | null = null

  let canvas: HTMLCanvasElement
  let arcs: SunburstArc[] = []
  let hoveredArc: SunburstArc | null = null

  $: sizeMode = $viewStore.sizeMode
  $: rootNode = rootNodeId !== null ? $scanStore.nodes[rootNodeId] : null
  $: selectedNodeId = $scanStore.selectedNodeId
  $: if (canvas) {
    rootNodeId
    $scanStore.nodes
    selectedNodeId
    hoveredArc
    sizeMode
    render()
  }

  onMount(() => {
    render()
  })

  function render() {
    if (!canvas) return
    arcs = layoutSunburst(rootNodeId, $scanStore.nodes, canvas.width, canvas.height, sizeMode)
    renderSunburst(canvas, arcs, rootNode, selectedNodeId, hoveredArc?.node.id ?? null, sizeMode)
  }

  function localPoint(event: MouseEvent) {
    const rect = canvas.getBoundingClientRect()
    return {
      x: ((event.clientX - rect.left) / rect.width) * canvas.width,
      y: ((event.clientY - rect.top) / rect.height) * canvas.height,
    }
  }

  function handleMove(event: MouseEvent) {
    const point = localPoint(event)
    hoveredArc = hitTestSunburst(arcs, point.x, point.y, canvas.width, canvas.height)
    canvas.style.cursor = hoveredArc ? 'pointer' : 'default'
    render()
  }

  function handleClick(event: MouseEvent) {
    const point = localPoint(event)
    const arc = hitTestSunburst(arcs, point.x, point.y, canvas.width, canvas.height)
    if (arc) {
      scanStore.selectNode(arc.node.id)
    }
  }

  function handleDoubleClick(event: MouseEvent) {
    const point = localPoint(event)
    const arc = hitTestSunburst(arcs, point.x, point.y, canvas.width, canvas.height)
    if (arc?.node.kind === 'directory') {
      viewStore.setSelectedRootNodeId(arc.node.id)
      scanStore.selectNode(arc.node.id)
    }
  }

  function moveUp() {
    if (!rootNode || rootNode.parent_id === null) return
    viewStore.setSelectedRootNodeId(rootNode.parent_id)
    scanStore.selectNode(rootNode.parent_id)
  }
</script>

<div class="sunburst-view">
  <canvas
    bind:this={canvas}
    width="920"
    height="620"
    on:mousemove={handleMove}
    on:mouseleave={() => {
      hoveredArc = null
      render()
    }}
    on:click={handleClick}
    on:dblclick={handleDoubleClick}
  ></canvas>

  {#if hoveredArc}
    <div class="hover-card">
      <strong>{hoveredArc.node.name}</strong>
      <span>{formatBytes(sizeOf(hoveredArc.node, sizeMode))}</span>
      <small>{hoveredArc.node.file_count.toLocaleString()} files</small>
    </div>
  {/if}

  <div class="sunburst-footer">
    <span>{rootNode?.name ?? 'No scan selected'} · {formatBytes(rootNode ? sizeOf(rootNode, sizeMode) : 0)}</span>
    <button type="button" class="secondary" on:click={moveUp} disabled={!rootNode || rootNode.parent_id === null}>
      Up
    </button>
  </div>
</div>
