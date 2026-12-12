/**
 * The PC's temperatures, as Rust reads them (src-tauri/src/thermal.rs): the bar's chip, the hot peek's words and the
 * gauges panel. A gauge is any reading with a ring, a name and a value: the usage's rows (usage.ts) are gauges too.
 */

import type { Lang } from './intent'
import { COLOR } from './power'
import type { Size } from './shapes'

/** What a part is, for its glyph and its word. Mirrored in src-tauri/src/thermal.rs. */
export type Kind = 'gpu' | 'drive'

/** A part's temperature in °C, and the line it warns at by itself. Mirrored in thermal.rs. */
export interface Part {
  name: string
  kind: Kind
  celsius: number
  warning: number
}

/** A thermometer on 16 units: the command bar's chip. */
export const THERMOMETER = 'M8 2.5A1.5 1.5 0 0 0 6.5 4v5.6a3 3 0 1 0 3 0V4A1.5 1.5 0 0 0 8 2.5zM8 7v5'

/** The temperatures the hot warning may fire at instead of each part's own (`HOTS` in settings.rs). */
export const HOTS = [70, 80, 90] as const
export type Hot = (typeof HOTS)[number]

/** A part running hot, as Rust tells it on thermal://hot: a battery peek's kind, so it moves and waits as they do. */
export type Heat = { kind: 'hot'; part: Part }

/**
 * The gauges panel: `width` px wide, a row every `row` px from `pad` px down, `side` px from the edges, each a `ring`
 * px ring, the batteries' small one, then its name `gap` px further and its value at the right end. `max` rows at
 * most: the island's window has no room for more. The usage and the temperatures together would pass that, so each
 * gets a column, side by side `side` px apart in a panel `wide` px wide.
 */
export const GAUGES = { width: 360, wide: 560, row: 36, pad: 16, side: 24, ring: 28, gap: 12, max: 6 } as const

/** A row of the gauges panel: its ring filled to `fill` out of 100 in `color`, around its glyph, then its name and its
 * value. */
export interface Gauge {
  id: string
  glyph: Kind | 'cpu' | 'memory' | 'network'
  name: string
  value: string
  fill: number
  color: string
  spoken: string
}

/**
 * The panel's size for its columns' rows: one column, or two side by side once both have rows, as tall as the taller:
 * 68 px for one row, 104 for two, 248 for six.
 */
export function gaugesSize(...columns: number[]): Size {
  const shown = columns.filter((rows) => rows > 0)
  return {
    width: shown.length > 1 ? GAUGES.wide : GAUGES.width,
    height: 2 * GAUGES.pad + Math.min(Math.max(0, ...shown), GAUGES.max) * GAUGES.row,
  }
}

const WORDS = {
  fr: {
    title: 'Températures',
    none: 'Aucune température lisible sur ce PC',
    hot: 'Trop chaud',
    kind: { gpu: 'Carte graphique', drive: 'SSD' },
  },
  en: {
    title: 'Temperatures',
    none: 'No temperature to read on this PC',
    hot: 'Running hot',
    kind: { gpu: 'GPU', drive: 'SSD' },
  },
} as const

/** The column's name in the panel, for a screen reader. */
export const title = (lang: Lang): string => WORDS[lang].title

/** A temperature, with a narrow no-break space before its unit, so it never wraps. */
export const degrees = (celsius: number): string => `${Math.round(celsius)}\u202f°C`

/** The line a part warns at: the one the settings pick, or else its own. */
export const lineOf = (part: Part, hot: Hot | null): number => hot ?? part.warning

/** A part's name, or its kind's word when the drive gave none. */
const nameOf = (part: Part, lang: Lang): string => part.name || WORDS[lang].kind[part.kind]

/**
 * The bar's chip, which is the answer: each part by what it is, « Carte graphique 57 °C · SSD 54 °C ». Before Rust has
 * answered, it is just the word; with nothing to read, it says so.
 */
export function answer(parts: readonly Part[] | undefined, lang: Lang): string {
  const words = WORDS[lang]
  if (!parts) return words.title
  if (!parts.length) return words.none
  return parts.map((p) => `${words.kind[p.kind]} ${degrees(p.celsius)}`).join(' · ')
}

/** Whether the bar's Enter opens the panel: not with nothing to read. */
export const opens = (parts: readonly Part[] | undefined): boolean => !!parts?.length

/**
 * The panel's rows, in Rust's order: the graphics cards, then the drives. A ring fills as its part nears its line, and
 * turns red there. A row's id is its kind and name, numbered when two share them.
 */
export function gauges(parts: readonly Part[], hot: Hot | null, lang: Lang): Gauge[] {
  const seen = new Map<string, number>()
  return parts.map((p) => {
    const key = `${p.kind}:${p.name}`
    const n = (seen.get(key) ?? 0) + 1
    seen.set(key, n)
    const line = lineOf(p, hot)
    const over = p.celsius >= line
    const name = nameOf(p, lang)
    return {
      id: n > 1 ? `${key}#${n}` : key,
      glyph: p.kind,
      name,
      value: degrees(p.celsius),
      fill: Math.min(100, Math.max(0, (p.celsius / line) * 100)),
      color: over ? COLOR.red : COLOR.green,
      spoken: `${name}, ${degrees(p.celsius)}${over ? `, ${WORDS[lang].hot.toLowerCase()}` : ''}`,
    }
  })
}

/** What a screen reader hears as the panel opens: every row. */
export const readOut = (rows: readonly Gauge[], lang: Lang): string =>
  `${WORDS[lang].title}. ${rows.map((r) => r.spoken).join('. ')}.`

/** The hot peek's two lines: the temperature, then the part. */
export const lines = (part: Part, lang: Lang): [string, string] => [degrees(part.celsius), nameOf(part, lang)]

/** What a screen reader hears as the hot peek shows. */
export const said = (part: Part, lang: Lang): string =>
  `${WORDS[lang].hot}, ${nameOf(part, lang)}, ${degrees(part.celsius)}`
