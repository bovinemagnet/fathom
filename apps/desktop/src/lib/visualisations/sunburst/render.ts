import { formatBytes } from '../../formatBytes'
import type { Node } from '../../api/types'
import { sizeOf, type SizeMode } from '../../nodeAnalysis'
import type { SunburstArc } from './types'

export function renderSunburst(
  canvas: HTMLCanvasElement,
  arcs: SunburstArc[],
  rootNode: Node | null,
  selectedNodeId: number | null,
  hoveredNodeId: number | null,
  sizeMode: SizeMode = 'apparent',
) {
  const context = canvas.getContext('2d')
  if (!context) return

  const width = canvas.width
  const height = canvas.height
  const centerX = width / 2
  const centerY = height / 2

  context.clearRect(0, 0, width, height)
  const gradient = context.createRadialGradient(centerX, centerY, 80, centerX, centerY, Math.min(width, height) / 2)
  gradient.addColorStop(0, '#101c2a')
  gradient.addColorStop(1, '#07101a')
  context.fillStyle = gradient
  context.fillRect(0, 0, width, height)

  arcs.forEach((arc) => {
    drawArc(context, centerX, centerY, arc, selectedNodeId, hoveredNodeId)
  })

  context.beginPath()
  context.arc(centerX, centerY, 66, 0, Math.PI * 2)
  context.fillStyle = '#0b1118'
  context.fill()
  context.strokeStyle = '#4e78ad'
  context.lineWidth = 1
  context.stroke()

  context.fillStyle = '#f5f7fb'
  context.textAlign = 'center'
  context.textBaseline = 'middle'
  context.font = '700 24px sans-serif'
  context.fillText(formatBytes(rootNode ? sizeOf(rootNode, sizeMode) : 0), centerX, centerY - 8)
  context.font = '14px sans-serif'
  context.fillStyle = '#91a2b8'
  context.fillText(rootNode ? 'Current folder' : 'No scan', centerX, centerY + 20)

  drawLabels(context, centerX, centerY, arcs, sizeMode)
}

function drawArc(
  context: CanvasRenderingContext2D,
  centerX: number,
  centerY: number,
  arc: SunburstArc,
  selectedNodeId: number | null,
  hoveredNodeId: number | null,
) {
  const isSelected = arc.node.id === selectedNodeId
  const isHovered = arc.node.id === hoveredNodeId

  context.beginPath()
  context.arc(centerX, centerY, arc.outerRadius, arc.startAngle, arc.endAngle)
  context.arc(centerX, centerY, arc.innerRadius, arc.endAngle, arc.startAngle, true)
  context.closePath()
  context.fillStyle = shadeColor(arc.color, arc.depth * -7 + (isHovered ? 12 : 0))
  context.fill()
  context.strokeStyle = isSelected ? '#f5f7fb' : 'rgba(7, 16, 26, 0.92)'
  context.lineWidth = isSelected ? 2 : 1
  context.stroke()
}

function drawLabels(
  context: CanvasRenderingContext2D,
  centerX: number,
  centerY: number,
  arcs: SunburstArc[],
  sizeMode: SizeMode,
) {
  context.textAlign = 'center'
  context.textBaseline = 'middle'

  arcs.forEach((arc) => {
    const span = arc.endAngle - arc.startAngle
    const radius = (arc.innerRadius + arc.outerRadius) / 2
    if (span * radius < 70 || arc.outerRadius - arc.innerRadius < 34) return

    const angle = (arc.startAngle + arc.endAngle) / 2
    const x = centerX + Math.cos(angle) * radius
    const y = centerY + Math.sin(angle) * radius
    const maxNameLength = span * radius > 150 ? 18 : 10
    const label = arc.node.name.length > maxNameLength ? `${arc.node.name.slice(0, maxNameLength - 1)}...` : arc.node.name

    context.font = arc.depth === 0 ? '700 14px sans-serif' : '12px sans-serif'
    context.fillStyle = '#f5f7fb'
    context.fillText(label, x, y - 7)
    if (span * radius > 130) {
      context.font = '12px sans-serif'
      context.fillStyle = 'rgba(245, 247, 251, 0.82)'
      context.fillText(formatBytes(sizeOf(arc.node, sizeMode)), x, y + 11)
    }
  })
}

function shadeColor(hex: string, percent: number): string {
  const value = Number.parseInt(hex.replace('#', ''), 16)
  const amount = Math.round(2.55 * percent)
  const r = Math.max(0, Math.min(255, (value >> 16) + amount))
  const g = Math.max(0, Math.min(255, ((value >> 8) & 0x00ff) + amount))
  const b = Math.max(0, Math.min(255, (value & 0x0000ff) + amount))
  return `rgb(${r}, ${g}, ${b})`
}
