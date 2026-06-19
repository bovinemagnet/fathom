import type { TreemapRect } from './types'

const colors = ['#19324b', '#1f4f70', '#275f80', '#2f7392', '#387ea0', '#4792b1']

export function renderTreemap(canvas: HTMLCanvasElement, rects: TreemapRect[]) {
  const context = canvas.getContext('2d')
  if (!context) return

  context.clearRect(0, 0, canvas.width, canvas.height)
  context.fillStyle = '#0c1520'
  context.fillRect(0, 0, canvas.width, canvas.height)
  context.font = '12px sans-serif'
  context.textBaseline = 'top'

  rects.forEach((rect, index) => {
    context.fillStyle = colors[index % colors.length]
    context.fillRect(rect.x, rect.y, rect.width, rect.height)
    context.strokeStyle = '#0b1118'
    context.strokeRect(rect.x, rect.y, rect.width, rect.height)
    context.fillStyle = '#f5f7fb'
    context.fillText(rect.node.name, rect.x + 8, rect.y + 8)
  })
}
