import { describe, expect, it } from 'vitest'
import { DEFAULTS, langFor, type Screen } from './settings'
import { WORDS, recorded, screenCard, screenName, side } from './settings.window'

const screen = (id: string, bounds: Screen['bounds'], main = false, name = ''): Screen => ({ id, name, main, bounds })
// A laptop, a 27" on its right a little higher, and a portrait screen on its left.
const LAPTOP = screen('laptop', [0, 0, 1920, 1080], true)
const WIDE = screen('wide', [1920, -360, 4480, 1080], false, 'DELL U2720Q')
const TALL = screen('tall', [-1080, -840, 0, 1080])
const SCREENS = [LAPTOP, WIDE, TALL]

describe('screens', () => {
  it('names the main one, then each by its own name or where it is, with its size', () => {
    expect(SCREENS.map((s) => screenName(s, SCREENS, 'en'))).toEqual([
      'Main screen, 1920 × 1080',
      'DELL U2720Q, 2560 × 1440',
      'Left screen, 1080 × 1920',
    ])
    expect(screenName(TALL, SCREENS, 'fr')).toBe('Écran de gauche, 1080 × 1920')
  })

  it('places a screen along the axis it is farther along, negative coordinates too', () => {
    expect(side(screen('a', [-2560, 0, 0, 1440]), LAPTOP)).toBe('left')
    expect(side(screen('a', [1920, 200, 3840, 1280]), LAPTOP)).toBe('right')
    expect(side(screen('a', [0, -1080, 1920, 0]), LAPTOP)).toBe('upper')
    expect(side(screen('a', [200, 1080, 2120, 2160]), LAPTOP)).toBe('lower')
  })

  it('follows the main screen by default, and checks it', () => {
    expect(screenCard(SCREENS, null, null)).toEqual({ line: 'follows', offers: true, checked: 'laptop' })
  })

  it('checks the screen picked, by the path Windows gives it now', () => {
    expect(screenCard(SCREENS, 'wide-before', 'wide')).toEqual({ line: 'picked', offers: true, checked: 'wide' })
  })

  it('says when the screen picked is missing, checks none and still offers the others', () => {
    expect(screenCard([LAPTOP], 'wide', null)).toEqual({ line: 'missing', offers: true, checked: '' })
  })

  it('offers no choice with one screen', () => {
    expect(screenCard([LAPTOP], null, null)).toEqual({ line: 'one', offers: false, checked: 'laptop' })
    expect(screenCard([], null, null)).toEqual({ line: 'one', offers: false, checked: '' })
  })
})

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
      '{"language":"system","tuck":{"music":"stays","timer":"tucks","time":"tucks"},"shortcuts":{"bar":null,"clipboard":null,"capture":null},"colour":"hex","chime":true,"low":20,"heat":true,"hot":null,"screen":null,"unshared":false}',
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
