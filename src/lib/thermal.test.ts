import { describe, expect, it } from 'vitest'
import { COLOR } from './power'
import { answer, degrees, gauges, gaugesSize, lines, opens, readOut, said, type Part } from './thermal'

const c = (n: number) => `${n}\u202f°C`
const gpu: Part = { name: 'NVIDIA GeForce RTX 4070 Laptop GPU', kind: 'gpu', celsius: 57, warning: 85 }
const ssd: Part = { name: 'Samsung SSD 990 EVO Plus 1TB', kind: 'drive', celsius: 54, warning: 81 }
const twin: Part = { ...ssd, celsius: 48 }

describe('Part', () => {
  it('speaks the shape Rust sends', () => {
    // The same text is in src-tauri/src/thermal.rs.
    expect(JSON.stringify(gpu)).toBe(
      '{"name":"NVIDIA GeForce RTX 4070 Laptop GPU","kind":"gpu","celsius":57,"warning":85}',
    )
  })
})

describe('answer', () => {
  it('gives each part by what it is, in the island’s language', () => {
    expect(answer([gpu, ssd], 'fr')).toBe(`Carte graphique ${c(57)} · SSD ${c(54)}`)
    expect(answer([gpu, ssd, twin], 'en')).toBe(`GPU ${c(57)} · SSD ${c(54)} · SSD ${c(48)}`)
  })

  it('is the word before Rust answers, and says plainly when nothing can be read', () => {
    expect(answer(undefined, 'fr')).toBe('Températures')
    expect(answer([], 'fr')).toBe('Aucune température lisible sur ce PC')
    expect(answer([], 'en')).toBe('No temperature to read on this PC')
    expect(opens(undefined)).toBe(false)
    expect(opens([])).toBe(false)
    expect(opens([ssd])).toBe(true)
  })
})

describe('gauges', () => {
  it('fills a ring as its part nears its own line, red from there', () => {
    const [card, drive] = gauges([gpu, { ...ssd, celsius: 81 }], null, 'en')
    expect(card).toMatchObject({ glyph: 'gpu', value: c(57), color: COLOR.green })
    expect(card.fill).toBeCloseTo((57 / 85) * 100)
    expect(drive).toMatchObject({ fill: 100, color: COLOR.red, spoken: `Samsung SSD 990 EVO Plus 1TB, ${c(81)}, running hot` })
  })

  it('takes the line the settings pick over each part’s own', () => {
    const [card] = gauges([{ ...gpu, celsius: 72 }], 70, 'fr')
    expect(card).toMatchObject({ fill: 100, color: COLOR.red, spoken: `NVIDIA GeForce RTX 4070 Laptop GPU, ${c(72)}, trop chaud` })
    expect(gauges([gpu], 90, 'fr')[0].fill).toBeCloseTo((57 / 90) * 100)
  })

  it('keeps two drives of one model apart, and names one without a name by its kind', () => {
    expect(gauges([ssd, twin], null, 'en').map((g) => g.id)).toEqual([
      'drive:Samsung SSD 990 EVO Plus 1TB',
      'drive:Samsung SSD 990 EVO Plus 1TB#2',
    ])
    expect(gauges([{ ...ssd, name: '' }], null, 'fr')[0].name).toBe('SSD')
  })

  it('reads every row out as the panel opens', () => {
    expect(readOut(gauges([gpu, ssd], null, 'en'), 'en')).toBe(
      `Temperatures. NVIDIA GeForce RTX 4070 Laptop GPU, ${c(57)}. Samsung SSD 990 EVO Plus 1TB, ${c(54)}.`,
    )
  })

  it('sizes the panel by its rows, six at most', () => {
    expect(gaugesSize(1)).toEqual({ width: 360, height: 68 })
    expect(gaugesSize(2)).toEqual({ width: 360, height: 104 })
    expect(gaugesSize(6)).toEqual({ width: 360, height: 248 })
    expect(gaugesSize(9)).toEqual(gaugesSize(6))
  })

  it('puts the usage and the temperatures side by side, as tall as the taller column', () => {
    expect(gaugesSize(5, 3)).toEqual({ width: 560, height: 212 })
    expect(gaugesSize(4, 6)).toEqual({ width: 560, height: 248 })
    expect(gaugesSize(5, 0)).toEqual({ width: 360, height: 212 })
    expect(gaugesSize(0, 3)).toEqual(gaugesSize(3))
  })
})

describe('the hot peek', () => {
  it('gives the temperature, then the part', () => {
    const hot = { ...gpu, celsius: 91.6 }
    expect(degrees(91.6)).toBe(c(92))
    expect(lines(hot, 'fr')).toEqual([c(92), 'NVIDIA GeForce RTX 4070 Laptop GPU'])
    expect(said(hot, 'en')).toBe(`Running hot, NVIDIA GeForce RTX 4070 Laptop GPU, ${c(92)}`)
    expect(said(hot, 'fr')).toBe(`Trop chaud, NVIDIA GeForce RTX 4070 Laptop GPU, ${c(92)}`)
  })
})
