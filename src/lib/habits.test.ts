import { describe, expect, it } from 'vitest'
import { choices } from './intent'
import { fade, habitKey, learned, predict, rank, remember, type Habit } from './habits'

const H = 3_600_000
const at = (day: number, hour: number, minute = 0) => new Date(2026, 11, 14 + day, hour, minute).getTime()
const apps = ['Discord', 'Disco Elysium', 'Spotify', 'Deezer', 'Steam', 'Visual Studio Code', 'Google Chrome', 'Notes'].map((name) => ({ name }))
const options = { apps, lang: 'fr', claudeApp: true, locale: 'fr-FR' } as const
const top = (line: string, habits: Habit[], now: number) => rank(choices(line, { ...options, now }), line, habits, now)[0]

describe('habitKey', () => {
  it('names what it keeps, and keeps no question, sum or big type', () => {
    const now = at(0, 9)
    const key = (line: string) => habitKey(choices(line, { ...options, now })[0])
    expect(key('discord')).toBe('app:Discord')
    expect(key('25m')).toBe('timer:1500000')
    expect(key('batterie')).toBe('battery')
    expect(key('quelle heure est-il')).toBe('clock:time')
    expect(key('meteo')).toBe('weather')
    expect(key('pourquoi le ciel est bleu')).toBeUndefined()
    expect(key('12*7')).toBeUndefined()
    expect(key('grand bonjour')).toBeUndefined()
  })
})

describe('remember and rank', () => {
  it('puts the choice picked for a word first once it clearly leads, not after one pick', () => {
    const now = at(0, 20)
    // `disco` ties between two apps: the rules ask Claude, and Tab offers both.
    expect(top('disco', [], now).kind).toBe('ask')
    let habits = remember([], 'disco', 'app:Disco Elysium', now)
    expect(top('disco', habits, now + H).kind).toBe('ask')
    habits = remember(habits, 'disco', 'app:Disco Elysium', now + 2 * H)
    const first = top('disco', habits, now + 3 * H)
    expect(first.kind === 'app' && first.app.name).toBe('Disco Elysium')
  })

  it('learns a line from the longer ones it starts', () => {
    const now = at(0, 9)
    const habits = remember(remember([], 'discord', 'app:Discord', now), 'discord', 'app:Discord', now)
    expect(learned(habits, 'disc', now).get('app:Discord')).toBeGreaterThan(0)
    expect(learned(habits, 'di', now).size).toBe(0)
  })

  it('never invents a choice the rules don\'t offer', () => {
    const now = at(0, 9)
    let habits: Habit[] = []
    for (let i = 0; i < 5; i++) habits = remember(habits, 'pourquoi le ciel est bleu', 'app:Spotify', now + i)
    const list = choices('pourquoi le ciel est bleu', { ...options, now })
    expect(rank(list, 'pourquoi le ciel est bleu', habits, now)).toEqual(list)
  })

  it('lets old uses fade, forgets a line unused for a month, and keeps at most 200', () => {
    expect(fade(0)).toBe(1)
    expect(fade(4 * 24 * H)).toBeCloseTo(0.5)
    const old = remember([], 'notes', 'app:Notes', at(0, 9))
    expect(remember(old, 'spot', 'app:Spotify', at(20, 9))).toHaveLength(2)
    expect(remember(old, 'spot', 'app:Spotify', at(40, 9)).map((h) => h.k)).toEqual(['app:Spotify'])
    let habits: Habit[] = []
    for (let i = 0; i < 300; i++) habits = remember(habits, `line ${i}`, `app:${i}`, at(0, 9) + i)
    expect(habits).toHaveLength(200)
    expect(habits.some((h) => h.q === 'line 299')).toBe(true)
  })
})

describe('predict', () => {
  it('offers what you do at this hour first', () => {
    let habits: Habit[] = []
    for (let d = 0; d < 10; d++) {
      habits = remember(habits, 'meteo', 'weather', at(d, 8))
      habits = remember(habits, 'spot', 'app:Spotify', at(d, 19))
    }
    expect(predict(habits, at(11, 8, 10))[0].key).toBe('weather')
    expect(predict(habits, at(11, 19, 30))[0].key).toBe('app:Spotify')
  })
})

// --- Weeks of use, simulated: how often the empty bar's three offers hold what comes next ---

/** A seeded random, so the weeks are the same at every run. */
function random(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

type Use = { hour: number; line: string; key: string; days?: 'week' | 'weekend' }
type Event = { now: number; line: string; key: string }

/** A person's day: uses within `spread` minutes after their usual hours, each skipped one day in five, plus two at random. */
function weeks(uses: Use[], noise: Use[], days: number, seed: number, spread = 50, change?: (day: number, use: Use) => Use): Event[] {
  const r = random(seed)
  const events: Event[] = []
  for (let d = 0; d < days; d++) {
    const weekend = [5, 6].includes(d % 7)
    for (const use of uses) {
      if ((use.days === 'week' && weekend) || (use.days === 'weekend' && !weekend) || r() < 0.2) continue
      const u = change ? change(d, use) : use
      events.push({ now: at(d, u.hour, Math.floor(r() * spread)), line: u.line, key: u.key })
    }
    for (let k = 0; k < 2; k++) {
      const u = noise[Math.floor(r() * noise.length)]
      events.push({ now: at(d, 8 + Math.floor(r() * 14), Math.floor(r() * 59)), line: u.line, key: u.key })
    }
  }
  return events.sort((a, b) => a.now - b.now)
}

const worker: Use[] = [
  { hour: 8, line: 'meteo', key: 'weather', days: 'week' },
  { hour: 9, line: 'disc', key: 'app:Discord', days: 'week' },
  { hour: 12, line: '25m', key: 'timer:1500000', days: 'week' },
  { hour: 14, line: 'code', key: 'app:Visual Studio Code', days: 'week' },
  { hour: 19, line: 'spot', key: 'app:Spotify' },
  { hour: 10, line: 'meteo', key: 'weather', days: 'weekend' },
  { hour: 21, line: 'steam', key: 'app:Steam', days: 'weekend' },
]
const gamer: Use[] = [
  { hour: 18, line: 'disco', key: 'app:Disco Elysium' },
  { hour: 19, line: 'discord', key: 'app:Discord' },
  { hour: 20, line: 'temp', key: 'temperature' },
  { hour: 21, line: 'steam', key: 'app:Steam' },
  { hour: 13, line: 'chrome', key: 'app:Google Chrome' },
]
const noise: Use[] = ['notes', 'batterie', 'heure', 'presse', 'cpu', 'chrome', '10m', 'capture'].map((line, i) => ({
  hour: 0,
  line,
  key: ['app:Notes', 'battery', 'clock:time', 'clipboard', 'usage:cpu', 'app:Google Chrome', 'timer:600000', 'capture'][i],
}))

/** How often the next use is the first of three offers made just before it, and among them, after two weeks. */
function hits(events: Event[], offer: (past: Event[], habits: Habit[], now: number) => string[]) {
  let habits: Habit[] = []
  let first = 0
  let three = 0
  let asked = 0
  events.forEach((e, i) => {
    if (e.now >= at(14, 0)) {
      const offered = offer(events.slice(0, i), habits, e.now)
      asked++
      if (offered[0] === e.key) first++
      if (offered.includes(e.key)) three++
    }
    habits = remember(habits, e.line, e.key, e.now)
  })
  return { first: first / asked, three: three / asked }
}
const learnedOffer = (_: Event[], habits: Habit[], now: number) => predict(habits, now).map((p) => p.key)
const lastThree = (past: Event[]) => [...new Set(past.map((e) => e.key).reverse())].slice(0, 3)
const mostUsed = (past: Event[]) => {
  const count = new Map<string, number>()
  past.forEach((e) => count.set(e.key, (count.get(e.key) ?? 0) + 1))
  return [...count].toSorted((a, b) => b[1] - a[1]).slice(0, 3).map(([k]) => k)
}
const pct = (x: number) => `${Math.round(x * 100)} %`

describe('weeks of use', () => {
  it.each([
    ['a worker', worker, 11, 50],
    ['a gamer', gamer, 23, 50],
    ['an irregular worker', worker, 5, 240],
  ] as const)('offers %s what comes next more often than the last three or the most used', (_, uses, seed, spread) => {
    const events = weeks(uses, noise, 56, seed, spread)
    const [mine, last, most] = [hits(events, learnedOffer), hits(events, lastThree), hits(events, mostUsed)]
    console.log(`${_}, first / among three: learned ${pct(mine.first)} / ${pct(mine.three)}, last three ${pct(last.first)} / ${pct(last.three)}, most used ${pct(most.first)} / ${pct(most.three)}`)
    expect(mine.three).toBeGreaterThan(Math.max(last.three, most.three) + 0.2)
    expect(mine.first).toBeGreaterThan(Math.max(last.first, most.first))
  })

  it('follows a change of habit within days', () => {
    // From day 28, the worker's evening music moves from Spotify to Deezer.
    const events = weeks(worker, noise, 56, 7, 50, (day, use) => (day >= 28 && use.key === 'app:Spotify' ? { ...use, line: 'deez', key: 'app:Deezer' } : use))
    let habits: Habit[] = []
    let firstDay: number | undefined
    for (const e of events) {
      habits = remember(habits, e.line, e.key, e.now)
      const day = Math.floor((e.now - at(0, 0)) / (24 * H))
      if (firstDay === undefined && day >= 28 && predict(habits, at(day + 1, 19, 15))[0].key === 'app:Deezer') firstDay = day + 1 - 28
    }
    console.log(`Deezer first in the evening after ${firstDay} days`)
    expect(firstDay).toBeLessThanOrEqual(5)
  })
})
