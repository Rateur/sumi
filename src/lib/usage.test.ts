import { describe, expect, it } from 'vitest'
import { answer, meters, readOut, type Load } from './usage'

const GIB = 2 ** 30
const load: Load = { cpu: 12.4, memory: [9.8 * GIB, 31.8 * GIB], gpu: 37, disk: 3, network: [1_234_000, 866_700_000] }

describe('Load', () => {
  it('speaks the shape Rust sends', () => {
    // The same text is in src-tauri/src/usage.rs.
    const sent: Load = { cpu: 12.5, memory: [10522669056, 34359738368], gpu: 37, disk: 3, network: null }
    expect(JSON.parse('{"cpu":12.5,"memory":[10522669056,34359738368],"gpu":37.0,"disk":3.0,"network":null}')).toEqual(sent)
  })
})

describe('answer', () => {
  it('gives the processor and the memory, in the island’s language', () => {
    expect(answer(load, undefined, 'fr')).toBe('Processeur 12\u202f% · Mémoire 9,8 / 32\u202fGo')
    expect(answer(load, undefined, 'en')).toBe('CPU 12\u202f% · Memory 9.8 / 32\u202fGB')
  })

  it('gives the part asked for', () => {
    expect(answer(load, 'gpu', 'fr')).toBe('Carte graphique 37\u202f%')
    expect(answer(load, 'disk', 'en')).toBe('Disk 3\u202f%')
    expect(answer(load, 'network', 'fr')).toBe('Réseau 1,2\u202fMbit/s')
    expect(answer(load, 'memory', 'en')).toBe('Memory 9.8 / 32\u202fGB')
  })

  it('is the word before Rust answers, and says plainly what can’t be read', () => {
    expect(answer(undefined, undefined, 'fr')).toBe('Utilisation')
    expect(answer(undefined, 'cpu', 'en')).toBe('CPU')
    expect(answer({ ...load, gpu: null }, 'gpu', 'fr')).toBe('Carte graphique · illisible')
    expect(answer({ ...load, gpu: null }, 'gpu', 'en')).toBe('GPU · can’t be read')
  })
})

describe('meters', () => {
  it('gives a row per part, filled to its share, in white', () => {
    const rows = meters(load, 'en')
    expect(rows.map((r) => [r.id, r.glyph, r.value])).toEqual([
      ['cpu', 'cpu', '12\u202f%'],
      ['memory', 'memory', '9.8 / 32\u202fGB'],
      ['gpu', 'gpu', '37\u202f%'],
      ['disk', 'drive', '3\u202f%'],
      ['network', 'network', '1.2\u202fMbps'],
    ])
    expect(rows.map((r) => r.fill)).toEqual([12.4, (100 * 9.8) / 31.8, 37, 3, (100 * 1_234_000) / 866_700_000])
    expect(new Set(rows.map((r) => r.color))).toEqual(new Set(['#fff']))
  })

  it('leaves out what can’t be read, and a link without a speed empty', () => {
    const rows = meters({ ...load, gpu: null, network: [5_000, 0] }, 'fr')
    expect(rows.map((r) => r.id)).toEqual(['cpu', 'memory', 'disk', 'network'])
    expect(rows[3]).toMatchObject({ value: '5\u202fkbit/s', fill: 0 })
  })

  it('writes a throughput in the unit its size takes', () => {
    const network = (bits: number) => meters({ ...load, network: [bits, 1e9] }, 'en')[4].value
    expect([0, 840_000, 12_300_000, 2_500_000_000].map(network)).toEqual([
      '0\u202fkbps',
      '840\u202fkbps',
      '12\u202fMbps',
      '2.5\u202fGbps',
    ])
  })

  it('reads every row out as the panel opens', () => {
    expect(readOut(meters({ ...load, gpu: null, disk: null, network: null }, 'fr'), 'fr')).toBe(
      'Utilisation. Processeur, 12\u202f%. Mémoire, 9,8 / 32\u202fGo.',
    )
  })
})
