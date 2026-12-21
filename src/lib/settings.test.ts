import { describe, expect, it } from 'vitest'
import { DEFAULTS, langFor, type Screen } from './settings'
import { WORDS, recorded, screenCard, screenMap, screenName, side } from './settings.window'

const screen = (id: string, bounds: Screen['bounds'], main = false, name = '', work = bounds): Screen => ({
  id,
  name,
  main,
  bounds,
  work,
})
// A laptop with its taskbar at the bottom, a 27" on its right a little higher, and a portrait screen on its left.
const LAPTOP = screen('laptop', [0, 0, 1920, 1080], true, '', [0, 0, 1920, 1032])
const WIDE = screen('wide', [1920, -360, 4480, 1080], false, 'DELL U2720Q')
const TALL = screen('tall', [-1080, -840, 0, 1080])
const SCREENS = [LAPTOP, WIDE, TALL]

describe('screens', () => {
  it('names the main one, then each by its own name or where it is, with its size', () => {
    expect(SCREENS.map((s) => screenName(s, SCREENS, 'en'))).toEqual([
      ['Main screen', '1920 × 1080'],
      ['DELL U2720Q', '2560 × 1440'],
      ['Left screen', '1080 × 1920'],
    ])
    expect(screenName(TALL, SCREENS, 'fr')).toEqual(['Écran de gauche', '1080 × 1920'])
  })

  it('places a screen along the axis it is farther along, negative coordinates too', () => {
    expect(side(screen('a', [-2560, 0, 0, 1440]), LAPTOP)).toBe('left')
    expect(side(screen('a', [1920, 200, 3840, 1280]), LAPTOP)).toBe('right')
    expect(side(screen('a', [0, -1080, 1920, 0]), LAPTOP)).toBe('upper')
    expect(side(screen('a', [200, 1080, 2120, 2160]), LAPTOP)).toBe('lower')
  })

  it('follows the main screen by default, and checks it with the island on it', () => {
    const card = { line: 'follows', offers: true, checked: 'laptop', island: 'laptop' }
    expect(screenCard(SCREENS, null, null)).toEqual(card)
  })

  it('checks the screen picked, by the path Windows gives it now', () => {
    expect(screenCard(SCREENS, 'wide-before', 'wide')).toEqual({
      line: 'picked',
      offers: true,
      checked: 'wide',
      island: 'wide',
    })
  })

  it('says when the screen picked is missing, checks none, still offers the others, the island on the main one', () => {
    expect(screenCard([LAPTOP], 'wide', null)).toEqual({ line: 'missing', offers: true, checked: '', island: 'laptop' })
  })

  it('offers no choice with one screen', () => {
    const card = { line: 'one', offers: false, checked: 'laptop', island: 'laptop' }
    expect(screenCard([LAPTOP], null, null)).toEqual(card)
    expect(screenCard([], null, null)).toEqual({ line: 'one', offers: false, checked: '', island: '' })
  })
})

describe('screenMap', () => {
  const box = ({ x, y, w, h }: { x: number; y: number; w: number; h: number }) => [x, y, w, h]

  it('fits one screen to the height, centred, inset 2 px, with its taskbar and the island at its top centre', () => {
    expect(screenMap([LAPTOP], 400, 120)).toEqual([
      { id: 'laptop', main: true, x: 95, y: 2, w: 209, h: 116, band: 'bottom', pill: 0.5 },
    ])
  })

  it('fits two screens side by side to the width, 4 px apart', () => {
    const right = screen('right', [1920, 0, 3840, 1080])
    expect(screenMap([LAPTOP, right], 384, 120).map(box)).toEqual([
      [2, 8, 188, 104],
      [194, 8, 188, 104],
    ])
  })

  it('stacks a screen above another', () => {
    const upper = screen('upper', [0, -1080, 1920, 0])
    expect(screenMap([LAPTOP, upper], 384, 120).map(box)).toEqual([
      [141, 62, 103, 56],
      [141, 2, 103, 56],
    ])
  })

  it('places a portrait screen at negative coordinates on the left', () => {
    expect(screenMap([TALL, LAPTOP], 384, 120).map(box)).toEqual([
      [100, 2, 64, 116],
      [168, 55, 116, 64],
    ])
  })

  it('keeps three screens inside the box, apart', () => {
    const map = screenMap(SCREENS, 300, 120)
    for (const s of map) {
      expect([s.x, s.y]).toEqual([Math.max(s.x, 0), Math.max(s.y, 0)])
      expect([s.x + s.w, s.y + s.h]).toEqual([Math.min(s.x + s.w, 300), Math.min(s.y + s.h, 120)])
    }
    const [laptop, wide, tall] = map
    expect(tall.x + tall.w).toBeLessThan(laptop.x)
    expect(laptop.x + laptop.w).toBeLessThan(wide.x)
    expect(wide.y).toBeLessThan(laptop.y)
  })

  it('never draws a screen under 24 px a side', () => {
    const huge = screen('huge', [0, 0, 7680, 4320], true)
    const tiny = screen('tiny', [7680, 0, 8320, 480])
    expect(box(screenMap([huge, tiny], 384, 120)[1]).slice(2)).toEqual([24, 24])
  })

  it('puts the taskbar on the edge the work area leaves, none when it hides, and the island over the rest', () => {
    const at = (work: Screen['work'], bounds: Screen['bounds'] = [0, 0, 1920, 1080]) => {
      const [s] = screenMap([screen('a', bounds, true, '', work)], 400, 120)
      return [s.band, s.pill]
    }
    expect(at([0, 0, 1920, 1032])).toEqual(['bottom', 0.5])
    expect(at([0, 48, 1920, 1080])).toEqual(['top', 0.5])
    expect(at([96, 0, 1920, 1080])).toEqual(['left', 0.525])
    expect(at([0, 0, 1824, 1080])).toEqual(['right', 0.475])
    expect(at([0, 0, 1920, 1080])).toEqual([null, 0.5])
    expect(at([-2464, 0, 0, 1440], [-2560, 0, 0, 1440])).toEqual(['left', 0.51875])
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
      '{"language":"system","tuck":{"music":"stays","timer":"tucks","time":"tucks"},"shortcuts":{"bar":null,"clipboard":null,"capture":null,"actions":null},"colour":"hex","chime":true,"low":20,"heat":true,"hot":null,"screen":null,"unshared":false,"habits":true,"updates":true,"files":false}',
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
