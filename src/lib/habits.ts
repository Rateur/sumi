import { fold, type App, type Choice } from './intent'

/**
 * What the command bar learns from use, without the DOM and without any model: which choice each line led to, how
 * often, how lately and at what hours. Two uses: the choice you picked for a line comes first the next time you type
 * it, and the empty bar offers what you're likely to want now. It only ever reorders what the bar already offers,
 * and never keeps a question sent to an assistant, a sum or a line shown in big type.
 */

/** One line and the choice it led to: `h` its uses by hour of the day as of `t` (ms), each fading with time. */
export interface Habit {
  q: string
  k: string
  t: number
  h: number[]
}

const DAY = 86_400_000
/** A use counts half as much after this long, so a new habit overtakes an old one within days. */
const HALF = 4 * DAY
/** Below this, a habit is forgotten: one use, about a month old. */
const FAINT = 0.005
/** At most this many habits are kept: the faintest go first. */
const KEEP = 200
/** The shortest line that counts as the start of another, so 'd' never stands for 'discord'. */
const PREFIX = 3

/** A choice as the habits name it, or nothing for what they never keep. */
export function habitKey(choice: Choice<App & { id?: string }>): string | undefined {
  switch (choice.kind) {
    case 'app':
      return `app:${choice.app.id ?? choice.app.name}`
    case 'timer':
      return `timer:${choice.ms}${choice.name ? `:${choice.name}` : ''}`
    case 'weather':
      return choice.city ? `weather:${choice.city}` : 'weather'
    case 'clock':
      return `clock:${choice.what}`
    case 'usage':
      return choice.what ? `usage:${choice.what}` : 'usage'
    case 'page':
      return `page:${choice.page}`
    case 'battery':
    case 'temperature':
    case 'clipboard':
    case 'capture':
    case 'settings':
      return choice.kind
    // A question, a sum, big type, a website, a path and a running timer's own buttons are never kept.
    default:
      return undefined
  }
}

/** A line as the habits compare it: folded, spaces collapsed. */
export const habitLine = (line: string) => fold(line.normalize('NFC')).trim().replace(/\s+/g, ' ')

/** How much a use made `age` ago still counts: whole now, half after `HALF`. */
export const fade = (age: number) => 2 ** (-Math.max(0, age) / HALF)

/** What `h` weighs at `now`: its uses, each faded by its age. */
export const weight = (h: Habit, now: number) => h.h.reduce((s, c) => s + c, 0) * fade(now - h.t)

/** Remembers that `line` led to `key` at `now`, and forgets what has faded away. */
export function remember(habits: readonly Habit[], line: string, key: string, now: number): Habit[] {
  const q = habitLine(line)
  if (!q) return [...habits]
  const hour = new Date(now).getHours()
  const found = habits.find((h) => h.q === q && h.k === key)
  const use = (h: number[]) => h.map((c, i) => c * fade(now - (found?.t ?? now)) + (i === hour ? 1 : 0))
  const next = found
    ? habits.map((h) => (h === found ? { ...h, t: now, h: use(h.h) } : h))
    : [...habits, { q, k: key, t: now, h: use(Array(24).fill(0)) }]
  const kept = next.filter((h) => weight(h, now) >= FAINT)
  return kept.length > KEEP ? kept.toSorted((a, b) => weight(b, now) - weight(a, now)).slice(0, KEEP) : kept
}

/**
 * Each key's learned weight for what's typed: its exact line counts whole, a longer line it starts counts half.
 * `discord` typed, then `disc` again, still knows what `disc` is the start of.
 */
export function learned(habits: readonly Habit[], line: string, now: number): Map<string, number> {
  const q = habitLine(line)
  const out = new Map<string, number>()
  if (q.length < PREFIX) return out
  for (const h of habits) {
    const match = h.q === q ? 1 : h.q.startsWith(q) ? 0.5 : 0
    if (match) out.set(h.k, (out.get(h.k) ?? 0) + match * weight(h, now))
  }
  return out
}

/**
 * The bar's choices for `line`, with the one you pick most for it first, once it clearly leads: more than one use's
 * worth and twice the weight of the next. Otherwise the order stays the rules'.
 */
export function rank<C extends Choice<App & { id?: string }>>(choices: readonly C[], line: string, habits: readonly Habit[], now: number): C[] {
  const weights = learned(habits, line, now)
  if (!weights.size) return [...choices]
  const scored = choices.map((c, i) => ({ c, i, w: weights.get(habitKey(c) ?? '') ?? 0 })).toSorted((a, b) => b.w - a.w || a.i - b.i)
  const [first, second] = scored
  if (first.w < 1.5 || first.w < 2 * (second?.w ?? 0) || first.i === 0) return [...choices]
  return [first.c, ...choices.filter((c) => c !== first.c)]
}

/** How much of `h` falls within an hour of `hour`, against an even spread over the day: 1 is no preference. */
function affinity(h: Habit, hour: number): number {
  const near = h.h[(hour + 23) % 24] / 2 + h.h[hour] + h.h[(hour + 1) % 24] / 2
  const all = h.h.reduce((s, c) => s + c, 0)
  return all ? (near / all) * 12 : 1
}

/**
 * What the empty bar offers at `now`: the `count` choices you're likeliest to want, by weight and the hours you used
 * them. One line per choice, the one you typed most for it.
 */
export function predict(habits: readonly Habit[], now: number, count = 3): { line: string; key: string }[] {
  const hour = new Date(now).getHours()
  const byKey = new Map<string, { score: number; line: string; w: number }>()
  for (const h of habits) {
    const w = weight(h, now)
    const score = w * (0.4 + 0.6 * affinity(h, hour))
    const seen = byKey.get(h.k)
    if (!seen) byKey.set(h.k, { score, line: h.q, w })
    else byKey.set(h.k, { score: seen.score + score, line: w > seen.w ? h.q : seen.line, w: Math.max(w, seen.w) })
  }
  return [...byKey]
    .toSorted((a, b) => b[1].score - a[1].score)
    .slice(0, count)
    .map(([key, v]) => ({ line: v.line, key }))
}
