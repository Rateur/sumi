import { describe, expect, it } from 'vitest'
import { clip, corner, paces, type Box } from './ink'

describe('paces', () => {
  const row = (top: number): Box => [8, top, 212, top + 36]

  it('leads with the bottom edge going down and the top edge going up', () => {
    expect(paces(row(4), row(80), 0.3, 0.5)).toEqual([0.3, 0.5, 0.3, 0.3])
    expect(paces(row(80), row(4), 0.3, 0.5)).toEqual([0.3, 0.3, 0.3, 0.5])
  })

  it('leads with the right edge going right, on both axes at once', () => {
    expect(paces([0, 0, 10, 10], [100, 50, 110, 60], 0.3, 0.5)).toEqual([0.5, 0.5, 0.3, 0.3])
  })

  it('moves both edges at one pace when the ink only grows or shrinks', () => {
    expect(paces([50, 0, 60, 10], [0, 0, 110, 10], 0.3, 0.5)).toEqual([0.3, 0.3, 0.3, 0.3])
    expect(paces([0, 0, 100, 36], [40, 8, 60, 28], 0.3, 0.5)).toEqual([0.3, 0.3, 0.3, 0.3])
  })
})

describe('corner', () => {
  it('is a round drop when small, the rest radius when large, and blends between', () => {
    expect(corner(14, 14)).toBe(7)
    expect(corner(16, 40)).toBe(8)
    expect(corner(60, 40)).toBe(4)
    expect(corner(24, 80)).toBeCloseTo(8, 5)
    expect(corner(0, 10)).toBe(0)
  })
})

describe('clip', () => {
  it('cuts the box out with its corners, never with a negative size', () => {
    expect(clip([10, 20, 30, 56], 18)).toBe('xywh(10.00px 20.00px 20.00px 36.00px round 18.00px)')
    expect(clip([10, 20, 5, 10], 2)).toBe('xywh(10.00px 20.00px 0.00px 0.00px round 2.00px)')
  })
})
