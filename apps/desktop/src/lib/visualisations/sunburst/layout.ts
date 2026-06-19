import type { Node } from '../../api/types'
import { sizeOf, type SizeMode } from '../../nodeAnalysis'
import type { SunburstArc } from './types'

const palette = ['#3b82f6', '#8b5cf6', '#ec4899', '#f59e0b', '#84cc16', '#14b8a6', '#f97316']

export function layoutSunburst(
  rootNodeId: number | null,
  nodes: Record<number, Node>,
  width: number,
  height: number,
  sizeMode: SizeMode = 'apparent',
): SunburstArc[] {
  if (rootNodeId === null) return []
  const root = nodes[rootNodeId]
  if (!root) return []

  const maxDepth = 4
  const centerRadius = 68
  const maxRadius = Math.max(centerRadius + 1, Math.min(width, height) / 2 - 28)
  const ringWidth = (maxRadius - centerRadius) / maxDepth
  const arcs: SunburstArc[] = []

  layoutChildren(root, 0, -Math.PI / 2, Math.PI * 1.5, palette[0])
  return arcs

  function layoutChildren(parent: Node, depth: number, startAngle: number, endAngle: number, inheritedColor: string) {
    if (depth >= maxDepth) return

    const children = parent.children
      .map((childId) => nodes[childId])
      .filter(Boolean)
      .filter((node) => sizeOf(node, sizeMode) > 0 || node.kind === 'directory')
      .sort((a, b) => sizeOf(b, sizeMode) - sizeOf(a, sizeMode))
      .slice(0, 48)

    const total = children.reduce((sum, node) => sum + Math.max(sizeOf(node, sizeMode), 1), 0)
    if (total <= 0) return

    let cursor = startAngle
    children.forEach((node, index) => {
      const span = ((endAngle - startAngle) * Math.max(sizeOf(node, sizeMode), 1)) / total
      const color = depth === 0 ? palette[index % palette.length] : inheritedColor
      const arc: SunburstArc = {
        node,
        startAngle: cursor,
        endAngle: cursor + span,
        innerRadius: centerRadius + depth * ringWidth,
        outerRadius: centerRadius + (depth + 1) * ringWidth,
        depth,
        color,
      }
      arcs.push(arc)

      if (node.kind === 'directory' && node.children.length > 0 && span > 0.02) {
        layoutChildren(node, depth + 1, arc.startAngle, arc.endAngle, color)
      }

      cursor += span
    })
  }
}

export function hitTestSunburst(
  arcs: SunburstArc[],
  x: number,
  y: number,
  width: number,
  height: number,
): SunburstArc | null {
  const dx = x - width / 2
  const dy = y - height / 2
  const radius = Math.sqrt(dx * dx + dy * dy)
  let angle = Math.atan2(dy, dx)
  if (angle < -Math.PI / 2) {
    angle += Math.PI * 2
  }

  for (let index = arcs.length - 1; index >= 0; index -= 1) {
    const arc = arcs[index]
    if (
      radius >= arc.innerRadius &&
      radius <= arc.outerRadius &&
      angle >= arc.startAngle &&
      angle <= arc.endAngle
    ) {
      return arc
    }
  }

  return null
}
