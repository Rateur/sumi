/**
 * The PC's usage, as Rust samples it (src-tauri/src/usage.rs): the bar's chip, and the gauges panel's rows beside the
 * temperatures, which follow it once a second while the panel is open.
 */

import type { Lang } from './intent'
import { percent } from './power'
import type { Gauge } from './thermal'

/**
 * One sample, null for what can't be read: the processor's busy share and the busiest graphics engine's, in %, the
 * memory in use and all there is, in bytes, the busiest drive's active time, in %, and the busiest network link's
 * throughput and its speed, in bits/s. Mirrored in src-tauri/src/usage.rs.
 */
export interface Load {
  cpu: number | null
  memory: [number, number] | null
  gpu: number | null
  disk: number | null
  network: [number, number] | null
}

/** What a usage row reads, in the panel's order. */
export const METERS = ['cpu', 'memory', 'gpu', 'disk', 'network'] as const
export type Meter = (typeof METERS)[number]

/** A meter on 16 units: the command bar's chip. */
export const METER = 'M2.5 11.5a5.5 5.5 0 0 1 11 0M8 11.5l2.5-3.5'

/** Their rings are white: a busy PC is no warning. */
const TINT = '#fff'

const WORDS = {
  fr: {
    title: 'Utilisation',
    meter: { cpu: 'Processeur', memory: 'Mémoire', gpu: 'Carte graphique', disk: 'Disque', network: 'Réseau' },
    none: 'illisible',
    bytes: 'Go',
    bits: ['kbit/s', 'Mbit/s', 'Gbit/s'],
  },
  en: {
    title: 'Usage',
    meter: { cpu: 'CPU', memory: 'Memory', gpu: 'GPU', disk: 'Disk', network: 'Network' },
    none: 'can’t be read',
    bytes: 'GB',
    bits: ['kbps', 'Mbps', 'Gbps'],
  },
} as const

/** The column's name in the panel, for a screen reader. */
export const title = (lang: Lang): string => WORDS[lang].title

/** A number as the island's language writes it, with one decimal under 10 and none from there. */
const number = (n: number, lang: Lang): string =>
  new Intl.NumberFormat(lang, { maximumFractionDigits: n < 9.95 ? 1 : 0 }).format(n)

/** The memory in use out of all there is, in GiB as Windows counts them: « 9,8 / 32 Go ». */
function memory([used, total]: [number, number], lang: Lang): string {
  const gib = (bytes: number) => bytes / 2 ** 30
  return `${number(gib(used), lang)} / ${Math.round(gib(total))}\u202f${WORDS[lang].bytes}`
}

/** A throughput in kilo-, mega- or gigabits per second, as an internet plan says it: « 1,2 Mbit/s ». */
function bits(perSecond: number, lang: Lang): string {
  const step = Math.min(2, Math.max(0, Math.floor(Math.log10(Math.max(perSecond, 1)) / 3) - 1))
  return `${number(perSecond / 1000 ** (step + 1), lang)}\u202f${WORDS[lang].bits[step]}`
}

/** A meter's value and how full its ring is, out of 100, or null when it can't be read. */
function reading(load: Load, meter: Meter, lang: Lang): { value: string; fill: number } | null {
  const share = (n: number) => Math.min(100, Math.max(0, n))
  if (meter === 'memory') return load.memory && { value: memory(load.memory, lang), fill: share((100 * load.memory[0]) / load.memory[1] || 0) }
  if (meter === 'network') {
    if (!load.network) return null
    const [throughput, speed] = load.network
    return { value: bits(throughput, lang), fill: speed ? share((100 * throughput) / speed) : 0 }
  }
  const n = load[meter]
  return n === null ? null : { value: percent(n), fill: share(n) }
}

/**
 * The bar's chip, which is the answer: the meter asked for, or the processor and the memory, « Processeur 12 % ·
 * Mémoire 9,8 / 32 Go ». Before Rust has answered, it is just the word.
 */
export function answer(load: Load | undefined, meter: Meter | undefined, lang: Lang): string {
  const words = WORDS[lang]
  if (!load) return meter ? words.meter[meter] : words.title
  const asked = meter ? [meter] : (['cpu', 'memory'] as const)
  const said = asked.flatMap((m) => {
    const r = reading(load, m, lang)
    return r ? [`${words.meter[m]} ${r.value}`] : []
  })
  return said.join(' · ') || `${meter ? words.meter[meter] : words.title} · ${words.none}`
}

/** The panel's usage rows, in `METERS`' order, without what can't be read. A drive's row wears the drive's glyph. */
export function meters(load: Load, lang: Lang): Gauge[] {
  return METERS.flatMap((meter) => {
    const r = reading(load, meter, lang)
    if (!r) return []
    const name = WORDS[lang].meter[meter]
    const glyph = meter === 'disk' ? 'drive' : meter
    return [{ id: meter, glyph, name, ...r, color: TINT, spoken: `${name}, ${r.value}` }]
  })
}

/** What a screen reader hears as the panel opens: every row, once. */
export const readOut = (rows: readonly Gauge[], lang: Lang): string =>
  `${WORDS[lang].title}. ${rows.map((r) => r.spoken).join('. ')}.`
