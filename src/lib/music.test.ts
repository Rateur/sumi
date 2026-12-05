import { describe, expect, it } from 'vitest'
import {
  HOLD,
  NEUTRAL,
  PAUSED,
  advancing,
  clockTime,
  nextChange,
  nextSecond,
  nobody,
  position,
  remaining,
  songs,
  update,
  type Player,
  type Players,
} from './music'

const T = 1_800_000_000_000
const player = (id: string, playing: boolean, more: Partial<Player> = {}): Player => ({
  id,
  title: id,
  artist: '',
  playing,
  canPlayPause: true,
  canNext: true,
  canPrevious: true,
  canSeek: true,
  endMs: 200_000,
  positionMs: 0,
  updatedMs: T,
  rate: 1,
  ...more,
})

// What the island shows at `now`: each player's id, asleep or not.
const shown = (known: Players, now: number) =>
  songs(known, now, new Map()).map((a) => [a.id, a.kind === 'music' && a.asleep])

describe('which players show', () => {
  it('shows a player that plays, and not one first seen paused', () => {
    const known = update(nobody(), [player('spotify', true), player('tab', false)], T)
    expect(shown(known, T)).toEqual([['spotify', false]])
  })

  it('keeps a paused player for a minute from the pause, then puts it to sleep', () => {
    let known = update(nobody(), [player('spotify', true)], T)
    // A long song sends nothing while it plays: the pause, ten minutes later, starts the minute.
    known = update(known, [player('spotify', false)], T + 600_000)
    expect(shown(known, T + 600_000 + PAUSED - 1)).toEqual([['spotify', false]])
    expect(shown(known, T + 600_000 + PAUSED)).toEqual([['spotify', true]])
    expect(nextChange(known, T + 600_000)).toBe(T + 600_000 + PAUSED)
    // Asleep, nothing more is due: it waits for its player.
    expect(nextChange(known, T + 600_000 + PAUSED)).toBeUndefined()
  })

  it('keeps a paused player awake while its panel is open, then for a minute from the close', () => {
    let known = update(nobody(), [player('spotify', true)], T)
    known = update(known, [player('spotify', false)], T)
    known = update(known, [player('spotify', false)], T + PAUSED, 'spotify')
    expect(shown(known, T + PAUSED)).toEqual([['spotify', false]])
    known = update(known, [player('spotify', false)], T + 90_000, 'spotify')
    expect(shown(known, T + 90_000 + PAUSED - 1)).toEqual([['spotify', false]])
    expect(shown(known, T + 90_000 + PAUSED)).toEqual([['spotify', true]])
    // Never played here: the panel can't show it, and nothing keeps it.
    expect(update(nobody(), [player('tab', false)], T, 'tab').playedAt.has('tab')).toBe(false)
  })

  it('wakes a player asleep as soon as it plays again', () => {
    let known = update(nobody(), [player('spotify', true)], T)
    known = update(known, [player('spotify', false)], T)
    known = update(known, [player('spotify', true)], T + PAUSED * 2)
    expect(shown(known, T + PAUSED * 2)).toEqual([['spotify', false]])
  })

  it('holds a player that vanishes for a moment, so a new session between songs doesn\'t blink', () => {
    let known = update(nobody(), [player('spotify', true)], T)
    known = update(known, [], T + 1000)
    expect(shown(known, T + 1000)).toHaveLength(1)
    expect(nextChange(known, T + 1000)).toBe(T + 1000 + HOLD)
    known = update(known, [], T + 1000 + HOLD)
    expect(shown(known, T + 1000 + HOLD)).toHaveLength(0)
  })

  it('lets a player asleep go once its app closes, after the same hold', () => {
    let known = update(nobody(), [player('spotify', true)], T)
    known = update(known, [player('spotify', false)], T)
    known = update(known, [], T + PAUSED * 2)
    expect(shown(known, T + PAUSED * 2)).toEqual([['spotify', true]])
    expect(nextChange(known, T + PAUSED * 2)).toBe(T + PAUSED * 2 + HOLD)
    known = update(known, [], T + PAUSED * 2 + HOLD)
    expect(shown(known, T + PAUSED * 2 + HOLD)).toHaveLength(0)
  })

  it('shows two players playing at once', () => {
    const known = update(nobody(), [player('spotify', true), player('chrome', true)], T)
    expect(shown(known, T).map(([id]) => id)).toEqual(['spotify', 'chrome'])
  })
})

describe('position', () => {
  it('moves on by itself while playing, at the playback rate', () => {
    expect(position(player('a', true, { positionMs: 10_000 }), T + 5_000)).toBe(15_000)
    expect(position(player('a', true, { positionMs: 10_000, rate: 2 }), T + 5_000)).toBe(20_000)
  })

  it('stays put while paused, and never passes the end', () => {
    expect(position(player('a', false, { positionMs: 10_000 }), T + 5_000)).toBe(10_000)
    expect(position(player('a', true, { positionMs: 199_000 }), T + 60_000)).toBe(200_000)
  })

  it('takes a position without a timestamp as current', () => {
    expect(position(player('a', true, { positionMs: 10_000, updatedMs: 0 }), T)).toBe(10_000)
  })

  it('stays put at a rate of zero or below, and so does the bar', () => {
    expect(position(player('a', true, { positionMs: 1_000, rate: 0 }), T + 30_000)).toBe(1_000)
    expect(position(player('a', true, { positionMs: 1_000, rate: -1 }), T + 30_000)).toBe(1_000)
    expect(advancing(player('a', true, { updatedMs: 0 }))).toBe(false)
    expect(advancing(player('a', true))).toBe(true)
  })
})

describe('nextSecond', () => {
  it('lands just past the next second of the song', () => {
    expect(nextSecond(player('a', true, { positionMs: 10_300 }), T)).toBe(701)
    expect(nextSecond(player('a', true, { positionMs: 10_300, rate: 2 }), T)).toBe(351)
  })

  it('stops at the end, and while the song stands still', () => {
    expect(nextSecond(player('a', true, { endMs: 200_999, positionMs: 200_999 }), T + 5_000)).toBeUndefined()
    expect(nextSecond(player('a', false, { positionMs: 10_300 }), T)).toBeUndefined()
  })
})

describe('remaining', () => {
  it('adds up with the time played to the length', () => {
    const p = player('a', true, { endMs: 180_000 })
    for (const at of [0, 1_001, 90_500, 179_999, 180_000])
      expect(Math.floor(at / 1000) * 1000 + remaining(p, at)).toBe(180_000)
    expect(clockTime(remaining(p, 0))).toBe('3:00')
  })
})

describe('clockTime', () => {
  it('writes minutes and seconds, and hours past an hour', () => {
    expect(clockTime(187_000)).toBe('3:07')
    expect(clockTime(3_727_000)).toBe('1:02:07')
    expect(clockTime(-5)).toBe('0:00')
  })
})

describe('songs', () => {
  it('uses the neutral tint until the artwork gives a colour', () => {
    const p = player('spotify', true)
    const known = update(nobody(), [p], T)
    expect(songs(known, T, new Map())[0]).toMatchObject({ kind: 'music', color: NEUTRAL, art: undefined, player: p })
    const art = new Map([['spotify', { url: 'data:image/png;base64,', color: '#ff0000' }]])
    expect(songs(known, T, art)[0]).toMatchObject({ color: '#ff0000', art: 'data:image/png;base64,' })
  })
})
