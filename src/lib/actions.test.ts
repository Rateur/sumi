import { describe, expect, it } from 'vitest'
import { actionRows, actions, filtered } from './actions'
import type { Lang } from './intent'

const now = new Date(2026, 11, 14, 9).getTime()
const apps = ['Spotify', 'Discord', 'Notes'].map((name) => ({ name }))
const options = (lang: Lang, more = {}) => ({ apps, lang, claudeApp: true, now, locale: lang === 'fr' ? 'fr-FR' : 'en-US', ...more })
const running = { timers: [{ id: 't', endsAt: now + 60_000 }] }
const paused = { timers: [{ id: 't', endsAt: now + 60_000, left: 60_000 }] }

describe('actions', () => {
  it.each(['fr', 'en'] as const)('gives each action its own kind, in %s', (lang) => {
    const list = actions(options(lang, running))
    // The rules read each line as the action it lists: a change to them that breaks one drops it from the list.
    expect(list.map((a) => a.choice.kind)).toEqual([
      'timer',
      'pause',
      'stop',
      'app',
      'site',
      'weather',
      'battery',
      'temperature',
      'usage',
      'clock',
      'calc',
      'calc',
      'large',
      'clipboard',
      'capture',
      'settings',
      'page',
      'update',
      'ask',
    ])
    expect(list.filter((a) => a.runs).map((a) => a.line)).toHaveLength(11)
  })

  it('lists only what can happen now', () => {
    const kinds = (more = {}) => actions(options('fr', more)).map((a) => a.choice.kind)
    expect(kinds()).not.toContain('pause')
    expect(kinds()).not.toContain('stop')
    expect(kinds(paused)).toContain('resume')
    expect(actions({ ...options('en'), apps: [] }).map((a) => a.choice.kind)).not.toContain('app')
  })

  it('opens the app you open most, or the first one', () => {
    const app = (line?: string) => actions(options('fr'), line).find((a) => a.choice.kind === 'app')
    expect(app()?.line).toBe('Spotify')
    expect(app('disc')?.choice.label).toMatch(/Discord/)
  })
})

describe('filtered', () => {
  it('keeps what holds every word typed, accents folded, in its name or its line', () => {
    const list = actions(options('fr'))
    expect(filtered(list, 'meteo').map((a) => a.name)).toEqual(['Météo'])
    expect(filtered(list, '25').map((a) => a.name)).toEqual(['Minuteur'])
    expect(filtered(list, 'presse hist').map((a) => a.name)).toEqual(['Historique du presse-papiers'])
    expect(filtered(list, '  ')).toHaveLength(list.length)
    expect(filtered(list, 'zzz')).toEqual([])
  })

  it('shows one row for none, and five at most', () => {
    expect([0, 1, 4, 16].map(actionRows)).toEqual([1, 1, 4, 5])
  })
})
