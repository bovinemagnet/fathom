import type { Node } from '../../api/types'
import type { TreemapRect } from './types'

export function layoutTreemap(nodes: Node[], width: number, height: number): TreemapRect[] {
  const total = nodes.reduce((sum, node) => sum + Math.max(node.apparent_bytes, 1), 0)
  let x = 0

  return nodes.map((node) => {
    const fraction = total === 0 ? 1 / Math.max(nodes.length, 1) : Math.max(node.apparent_bytes, 1) / total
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
