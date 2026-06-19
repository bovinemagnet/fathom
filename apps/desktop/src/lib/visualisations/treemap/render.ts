import { sizeOf, type SizeMode } from '../../nodeAnalysis'
import { formatBytes } from '../../formatBytes'
import type { TreemapRect } from './types'

const colors = ['#19324b', '#1f4f70', '#275f80', '#2f7392', '#387ea0', '#4792b1']

export function renderTreemap(
  canvas: HTMLCanvasElement,
  rects: TreemapRect[],
  selectedNodeId: number | null = null,
  hoveredNodeId: number | null = null,
  sizeMode: SizeMode = 'apparent',
) {
  const context = canvas.getContext('2d')
  if (!context) return

  context.clearRect(0, 0, canvas.width, canvas.height)
  context.fillStyle = '#0c1520'
  context.fillRect(0, 0, canvas.width, canvas.height)
  context.font = '12px sans-serif'
  context.textBaseline = 'top'

  rects.forEach((rect, index) => {
    const isSelected = rect.node.id === selectedNodeId
    const isHovered = rect.node.id === hoveredNodeId
    context.fillStyle = isHovered ? '#5eb0ff' : colors[index % colors.length]
    context.fillRect(rect.x, rect.y, rect.width, rect.height)
    context.strokeStyle = isSelected ? '#f5f7fb' : '#0b1118'
    context.lineWidth = isSelected ? 2 : 1
    context.strokeRect(rect.x, rect.y, rect.width, rect.height)
    context.fillStyle = '#f5f7fb'
    if (rect.width > 64) {
      const maxTextWidth = Math.max(20, rect.width - 16)
      context.fillText(rect.node.name, rect.x + 8, rect.y + 8, maxTextWidth)
      context.fillStyle = 'rgba(245, 247, 251, 0.78)'
      context.fillText(formatBytes(sizeOf(rect.node, sizeMode)), rect.x + 8, rect.y + 26, maxTextWidth)
    }
  })
}
