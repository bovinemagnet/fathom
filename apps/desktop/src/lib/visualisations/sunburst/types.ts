import type { Node } from '../../api/types'

export interface SunburstArc {
  node: Node
  startAngle: number
  endAngle: number
  innerRadius: number
  outerRadius: number
  depth: number
  color: string
}
