import { describe, expect, it } from 'vitest'
import { DEFAULTS, langFor } from './settings'
import { WORDS, recorded } from './settings.window'

const press = (key: string, code: string, held: { ctrl?: boolean; alt?: boolean; shift?: boolean; win?: boolean }) => ({
  key,
  code,
  ctrlKey: !!held.ctrl,
  altKey: !!held.alt,
  shiftKey: !!held.shift,
  metaKey: !!held.win,
})

describe('DEFAULTS', () => {
  it('speak the file as Rust writes it', () => {
    // The same text is in src-tauri/src/settings.rs.
    expect(JSON.stringify(DEFAULTS)).toBe(
      '{"language":"system","tuck":{"music":"stays","timer":"tucks","time":"tucks"},"shortcuts":{"bar":null,"clipboard":null,"capture":null},"colour":"hex","chime":true,"low":20,"heat":true,"hot":null}',
    )
  })
})

describe('langFor', () => {
  it("follows the system's language, unless one is picked", () => {
    expect(langFor('system', '', 'fr-FR')).toBe('fr')
    expect(langFor('system', '', 'en-GB')).toBe('en')
    expect(langFor('en', '', 'fr-FR')).toBe('en')
    expect(langFor('fr', '', 'en-US')).toBe('fr')
  })

  it("lets the site's frames ask for theirs, as the island does", () => {
    expect(langFor('system', '?lang=fr', 'en-US')).toBe('fr')
  })
})

describe('recorded', () => {
  it('writes a press as Sumi shows shortcuts, Win first', () => {
    expect(recorded(press('s', 'KeyS', { win: true, alt: true }))).toBe('Win+Alt+S')
    expect(recorded(press('K', 'KeyK', { ctrl: true, alt: true, shift: true }))).toBe('Ctrl+Alt+Shift+K')
    expect(recorded(press('F9', 'F9', { alt: true }))).toBe('Alt+F9')
    expect(recorded(press(' ', 'Space', { ctrl: true, alt: true }))).toBe('Ctrl+Alt+Space')
  })

  it("takes the letter the layout types, and a digit's key as AZERTY has it unshifted", () => {
    // The key marked A on AZERTY sits where QWERTY has Q.
    expect(recorded(press('a', 'KeyQ', { win: true, alt: true }))).toBe('Win+Alt+A')
    expect(recorded(press('&', 'Digit1', { ctrl: true, shift: false }))).toBe('Ctrl+1')
    // AltGr+E types € on AZERTY: the key stays E.
    expect(recorded(press('€', 'KeyE', { ctrl: true, alt: true }))).toBe('Ctrl+Alt+E')
  })

  it('waits while only modifiers are down', () => {
    for (const key of ['Control', 'Alt', 'AltGraph', 'Shift', 'Meta']) {
      expect(recorded(press(key, '', { ctrl: true }))).toBeUndefined()
    }
  })

  it('refuses a press that typing would set off, or a key Sumi takes no shortcut on', () => {
    expect(recorded(press('s', 'KeyS', {}))).toBe(false)
    expect(recorded(press('S', 'KeyS', { shift: true }))).toBe(false)
    expect(recorded(press('Enter', 'Enter', { ctrl: true }))).toBe(false)
    expect(recorded(press('Tab', 'Tab', { alt: true }))).toBe(false)
  })
})

describe('WORDS', () => {
  it('has every word in both languages', () => {
    const keys = (o: object): string[] =>
      Object.entries(o).flatMap(([k, v]) => (typeof v === 'object' ? keys(v).map((s) => `${k}.${s}`) : [k]))
    expect(keys(WORDS.fr)).toEqual(keys(WORDS.en))
  })
})
