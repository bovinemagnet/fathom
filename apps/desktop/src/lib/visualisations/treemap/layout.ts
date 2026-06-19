import type { Node } from '../../api/types'
import { sizeOf, type SizeMode } from '../../nodeAnalysis'
import type { TreemapRect } from './types'

export function layoutTreemap(
  nodes: Node[],
  width: number,
  height: number,
  sizeMode: SizeMode = 'apparent',
): TreemapRect[] {
  const sortedNodes = [...nodes].sort((a, b) => sizeOf(b, sizeMode) - sizeOf(a, sizeMode))
  const total = sortedNodes.reduce((sum, node) => sum + Math.max(sizeOf(node, sizeMode), 1), 0)
  let x = 0

  return sortedNodes.map((node) => {
    const fraction =
      total === 0 ? 1 / Math.max(nodes.length, 1) : Math.max(sizeOf(node, sizeMode), 1) / total
    const rectWidth = Math.max(width * fraction, 40)
    const rect: TreemapRect = {
      node,
      x,
      y: 0,
      width: Math.min(rectWidth, width - x),
      height,
    }
    x += rect.width
    return rect
  })
}
