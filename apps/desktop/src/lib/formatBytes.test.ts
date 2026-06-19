import { describe, expect, it } from 'vitest'

import { formatBytes } from './formatBytes'

describe('formatBytes', () => {
  it('formats bytes', () => {
    expect(formatBytes(932)).toBe('932 B')
  })

  it('formats gigabytes with one decimal place', () => {
    expect(formatBytes(12.4 * 1024 * 1024 * 1024)).toBe('12.4 GB')
  })

  it('formats terabytes', () => {
    expect(formatBytes(1.2 * 1024 * 1024 * 1024 * 1024)).toBe('1.2 TB')
  })
})
