<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { emit, listen as hear } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { tick, untrack } from 'svelte'
  import { quintOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { fly, scale } from 'svelte/transition'
  import logo from '../assets/logo.svg'
  import { ACTION_WORDS } from '../lib/actions'
  import { CLIPBOARD_WORDS, FORMATS, GLYPHS as ITEMS, formatted } from '../lib/clipboard'
  import { Ink, clip, corner, paces, type Box } from '../lib/ink'
  import { percent } from '../lib/power'
  import { CHOSEN, DEFAULTS, LOWS, SHORTCUTS, SLIDERS, langFor, type Chosen, type Settings, type View, type Which } from '../lib/settings'
  import { HOTS, degrees } from '../lib/thermal'
  import { ACTIONS, CAPTURE, GLYPHS, NEWS, WORDS, recorded, screenCard, screenMap, screenName, type Page } from '../lib/settings.window'
  import { DRAWINGS, chip, sky } from '../lib/weather'
  import { WORDS as WELCOME, keysOf } from '../lib/welcome'

  // The settings window: the island, opened. A pill of pages on top, under it the island showing what the page
  // changes, then the page's settings on black panels. Each change goes to Rust at once (settings.rs), which keeps it,
  // applies it and sends back what the window shows. The browser has no Rust: a stand-in keeps the choices, so the
  // window can be tried with `npm run dev` at /settings.html. In the app, nothing shows before Rust's answer.
  const tauri = isTauri()
  const FIRST_FREE = ['Win+Alt+S', 'Win+Alt+V', 'Win+Alt+C', 'Win+Alt+A']
  let view = $state<View>({
    settings: DEFAULTS,
    keys: FIRST_FREE,
    startup: true,
    clipboard: [true, true],
    weather: true,
    update: null,
    store: false,
    version: import.meta.env.VITE_VERSION,
    // A laptop, a 27" on its right and a portrait screen on its left, whose taskbar hides itself.
    screens: [
      { id: 'laptop', name: '', main: true, bounds: [0, 0, 1920, 1080], work: [0, 0, 1920, 1032] },
      { id: 'wide', name: 'DELL U2720Q', main: false, bounds: [1920, -360, 4480, 1080], work: [1920, -360, 4480, 1008] },
      { id: 'tall', name: '', main: false, bounds: [-1080, -840, 0, 1080], work: [-1080, -840, 0, 1080] },
    ],
    chosen: null,
  })
  let ready = $state(!tauri)
  const lang = $derived(langFor(view.settings.language, location.search, navigator.language))
  const words = $derived(WORDS[lang])
  const PAGES: Page[] = ['general', 'activities', 'command', 'clipboard', 'weather', 'news', 'about']
  // The page asked for: in the URL's fragment as the window opens, then by settings://page (settings.rs). `files`, from
  // the bar's « Activer la recherche de fichiers », is the Command bar page with its switch in sight.
  const asked = (id: string) => (PAGES as string[]).includes(id) || id === 'files'
  const pageOf = (id: string): Page => {
    if (id !== 'files') return id as Page
    // The row comes once the settings are read: looked for over a second at most, then left alone.
    let frames = 60
    const reveal = () => {
      const row = document.getElementById('files')
      if (row) row.scrollIntoView({ block: 'center' })
      else if (--frames > 0) requestAnimationFrame(reveal)
    }
    tick().then(reveal)
    return 'command'
  }
  let page = $state<Page>(asked(location.hash.slice(1)) ? pageOf(location.hash.slice(1)) : 'general')
  const reduced = $derived(prefersReducedMotion.current)
  let width = $state(0)

  type Act = 'pause' | 'clear' | 'forget' | 'code' | 'bug'
  const LINKS = ['code', 'bug'] as const
  type Call =
    | ['settings_set', { settings: Settings }]
    | ['settings_startup', { on: boolean }]
    | ['settings_act', { act: Act }]

  async function call(...[command, args]: Call) {
    if (tauri) {
      view = await invoke<View>(command, args)
      return
    }
    if (command === 'settings_set') {
      view.settings = args.settings
      view.keys = SHORTCUTS.map((which, i) => args.settings.shortcuts[which] ?? FIRST_FREE[i])
      view.chosen = view.screens.find((s) => s.id === args.settings.screen)?.id ?? null
    } else if (command === 'settings_startup') view.startup = args.on
    else if (args.act === 'pause') view.clipboard = [false, view.clipboard[1]]
    else if (args.act === 'clear') view.clipboard = [view.clipboard[0], view.clipboard[0]]
    else if (args.act === 'forget') view.weather = false
  }

  const set = (patch: Partial<Settings>) => call('settings_set', { settings: { ...view.settings, ...patch } })

  // What the tray changed meanwhile, such as a pause, shows as the window comes back to the front, and a screen
  // plugged in or out as the island hears it.
  const refresh = () =>
    invoke<View>('settings_view').then((next) => {
      view = next
      ready = true
    })
  if (tauri) {
    refresh()
    getCurrentWindow().onFocusChanged(({ payload: focused }) => focused && refresh())
    hear('island://screens', refresh)
    hear<string>('settings://page', ({ payload }) => asked(payload) && (page = pageOf(payload)))
    hear<string>('updates://found', ({ payload }) => (view.update = payload))
    hear<number>('updates://progress', ({ payload }) => (got = payload))
  }

  // --- About: the updates. Asking and installing answer here; the island says it on its own side. ---

  let updating = $state<'checking' | 'current' | 'offline' | 'installing' | 'failed'>()
  let got = $state(0)
  async function checkNow() {
    updating = 'checking'
    if (!tauri) return void setTimeout(() => (updating = 'current'), 600)
    try {
      view.update = await invoke<string | null>('updates_check')
      updating = view.update ? undefined : 'current'
    } catch {
      updating = 'offline'
    }
  }
  function installNow() {
    updating = 'installing'
    got = 0
    if (tauri) invoke('updates_install').catch(() => (updating = 'failed'))
  }

  // --- Motion helpers: one-shot, transform and opacity only, so nothing is left running ---

  const SPRING = 'linear(0, 0.06 2%, 0.23 5%, 0.5 9.6%, 0.77 15%, 0.93 21%, 1.02 28%, 1.04 34%, 1.03 42%, 1.005 55%, 0.998 70%, 1)'
  /** What a page shows leaves faster than it came. */
  const LEAVE = $derived({ duration: reduced ? 0 : 100, start: 0.94 })
  /** A word that changes rolls: the old one rises out, the new one rises in after it. */
  const ROLL_IN = $derived({ y: 7, delay: 60, duration: reduced ? 0 : 260, easing: quintOut })
  const ROLL_OUT = $derived({ y: -6, duration: reduced ? 0 : 90 })
  const play = (el: Element | undefined, frames: Keyframe[], options: KeyframeAnimationOptions) => !reduced && el?.animate(frames, options)

  // --- The nav: the pages' glyphs in a pill; the page shown is ink that says its name ---

  // The drop runs to the new glyph stretched along its way, thinner the faster it goes, lands round, then springs open
  // to say the page's name, as the island springs its width. A satellite drop pinches off its tail and follows. The
  // glyphs make room by transform; only the ink's clip changes each frame, and only while it moves.
  const SLOT = 40
  const GAP = 2
  const PAD = 4
  let navWidth = $state(0)
  let names = $state<Partial<Record<Page, number>>>({})
  let placed = $state(false)
  const layout = $derived.by(() => {
    const ws = PAGES.map((p) => (p === page ? Math.ceil(54 + (names[p] ?? 0)) : SLOT))
    const total = PAD * 2 + ws.reduce((a, b) => a + b, 0) + GAP * (PAGES.length - 1)
    const left = Math.round((navWidth - total) / 2)
    let x = left + PAD
    const xs = ws.map((w) => (x += w + GAP) - w - GAP)
    return { left, right: left + total, xs, ws }
  })
  let navInkEl = $state<HTMLElement>()
  let beadEl = $state<HTMLElement>()
  let named = $state<Page>()
  let navInk: Ink | undefined
  let landing: { drop: Box; cap: Box; id: Page } | undefined
  let inkedPage: Page | undefined
  function navFrame([l, t, r, b]: Box, now: number) {
    const speed = navInk ? Math.abs(navInk.edges[0].velocity + navInk.edges[2].velocity) / 2 : 0
    const sq = landing ? Math.min(6, speed * 0.006) : 0
    if (navInkEl) navInkEl.style.clipPath = clip([l, t + sq, r, b - sq], (b - t) / 2 - sq)
    if (landing && navInk?.near(landing.drop, 3)) {
      const { cap, id } = landing
      landing = undefined
      navInk.to(cap, now, [0.46, 0.3, 0.46, 0.3], 0.26)
      named = id
    }
  }
  $effect(() => {
    const i = PAGES.indexOf(page)
    const x = layout.xs[i]
    if (!navInkEl || !navWidth) return
    const cap: Box = [x, 4, x + layout.ws[i], 44]
    const drop: Box = [x, 4, x + SLOT, 44]
    navInk ??= new Ink(cap, navFrame)
    if (page !== inkedPage && inkedPage && !reduced) {
      const from = navInk.box
      named = undefined
      landing = { drop, cap, id: page }
      const [a, b] = [(from[0] + from[2]) / 2, x + SLOT / 2]
      if (Math.abs(b - a) >= 90)
        play(beadEl, [{ transform: `translateX(${a}px) scale(.4)` }, { transform: `translateX(${b}px) scale(1)`, offset: 0.8 }, { transform: `translateX(${b}px) scale(0)` }], { duration: 640, easing: 'cubic-bezier(.3, 0, 0, 1)' })
      navInk.to(drop, performance.now(), paces(from, drop, 0.26, 0.42), 0.06)
    } else if (landing) {
      // The same page, laid out again mid-run: the drop keeps going, to the new place.
      landing.drop = drop
      landing.cap = cap
    } else {
      navInk.jump(cap)
      named = page
    }
    inkedPage = page
  })
  // The glyphs glide once they have their first place, not into it.
  $effect(() => {
    if (!ready || placed) return
    const t = setTimeout(() => (placed = true), 120)
    return () => clearTimeout(t)
  })
  // A button that goes once used leaves the focus on the page's name, never on nothing.
  const thenName = (act: Act) =>
    call('settings_act', { act })
      .then(() => tick())
      .then(() => document.querySelector<HTMLElement>('nav button[aria-current]')?.focus())

  // --- Nouveautés: what the release brings, then the shortcuts to try; the island shows the one pointed at ---

  let told = $state<(typeof NEWS.items)[number] | Which>(NEWS.items[0])
  const shortcut = (what: typeof told): what is Which => (SHORTCUTS as readonly string[]).includes(what)
  const tell = (what: typeof told) => {
    told = what
    if (shortcut(what)) shown = what
  }
  // Tried from here, a shortcut's own event opens what it opens, as the keys would.
  const tryIt = (which: Which) => tauri && emit(`${which}://toggle`).catch(console.error)

  // --- The island under the nav: one black shape that springs to what each page shows ---

  const heroSize = $derived.by((): [number, number] => {
    if (page === 'general') return [640, 188]
    if (page === 'activities') return [640, 148]
    if (page === 'command') return [480, 44]
    if (page === 'clipboard') return [480, view.clipboard[1] ? 170 : 90]
    if (page === 'weather') return view.weather ? [300, 56] : [200, 34]
    if (page === 'news') return [480, 44]
    return [132, 34]
  })
  const slotHeight = $derived(page === 'command' || page === 'news' ? 110 : page === 'about' ? 92 : heroSize[1] + 16)
  let islEl = $state<HTMLElement>()
  let ringEl = $state<HTMLElement>()
  let stackEl = $state<HTMLElement>()
  let heroInk: Ink | undefined
  let shaped = ''
  let stackTop = 0
  let shapeTimer: ReturnType<typeof setTimeout> | undefined
  function heroFrame(box: Box) {
    const round = Math.min(32, (box[2] - box[0]) / 2, (box[3] - box[1]) / 2)
    if (islEl) islEl.style.clipPath = clip(box, round)
    if (ringEl) ringEl.style.clipPath = clip([box[0] - 1, box[1] - 1, box[2] + 1, box[3] + 1], round + 1)
  }
  // Where the page sat before the island changed size on the same page, so it can glide to its new place.
  $effect.pre(() => {
    void heroSize
    if (stackEl) stackTop = stackEl.getBoundingClientRect().top
  })
  // Opening leads with the width and bounces a little; closing leads with the height and never overshoots (motion.ts).
  $effect(() => {
    const [w, h] = heroSize
    const to: Box = [320 - w / 2, 0, 320 + w / 2, h]
    const key = `${page}:${w}:${h}`
    if (!islEl || key === shaped) return
    const samePage = shaped.startsWith(`${page}:`)
    shaped = key
    clearTimeout(shapeTimer)
    if (!heroInk || reduced) {
      heroInk ??= new Ink(to, heroFrame)
      return heroInk.jump(to)
    }
    const [l, t, r, b] = heroInk.box
    const [w0, h0] = [r - l, b - t]
    const grows = w * h >= w0 * h0
    const wb = grows && w >= w0 ? 0.26 : 0
    const hb = grows && h >= h0 ? 0.18 : 0
    const ink = heroInk
    const start = () => ink.to(to, performance.now(), grows ? [0.46, 0.3, 0.46, 0.52] : [0.4, 0.3, 0.4, 0.34], [wb, 0, wb, hb])
    if (grows) start()
    else shapeTimer = setTimeout(start, 60)
    if (samePage && stackEl) {
      const dy = stackTop - stackEl.getBoundingClientRect().top
      if (Math.abs(dy) > 0.5) play(stackEl, [{ transform: `translateY(${dy}px)` }, { transform: 'none' }], { duration: 420, easing: 'cubic-bezier(.3, 0, 0, 1)' })
    }
  })

  // --- Général: the screens as Windows arranges them; the island's is filled with paper ink and greets ---

  const card = $derived(screenCard(view.screens, view.settings.screen, view.chosen))
  const MAP_W = 612
  const MAP_H = 150
  const mapped = $derived(screenMap(view.screens, MAP_W, MAP_H))
  // A stand under each screen that has none below it.
  const standing = (s: (typeof mapped)[number]) => !mapped.some((o) => o !== s && o.x < s.x + s.w && o.x + o.w > s.x && o.y >= s.y + s.h - 2)

  // Another screen and the ink gathers into a drop at the island, flies there in an arc, stretched along its way, and
  // spreads down from the island through the screen. The island goes into the drop and comes out where it lands.
  let mapInk = $state<HTMLElement>()
  let isleEl = $state<HTMLElement>()
  let isleAt = $state('')
  let helloWidth = $state(0)
  let mapDrop: Ink | undefined
  let flight: { phase: 'gather' | 'fly' | 'spread'; drop: Box; land: Box; to: Box; id: string } | undefined
  let inkedScreen = ''
  // The ink's layer reaches this far above the map, so the drop's arc isn't cut off.
  const SKY = 20
  const lifted = ([l, t, r, b]: Box): Box => [l, t + SKY, r, b + SKY]
  const screenBox = (s: { x: number; y: number; w: number; h: number }): Box => [s.x, s.y, s.x + s.w, s.y + s.h]
  const dropAt = (s: { x: number; y: number; w: number; pill: number }): Box => {
    const x = s.x + s.w * s.pill
    return [x - 7, s.y + 1, x + 7, s.y + 15]
  }
  const isle = $derived(mapped.find((m) => m.id === isleAt))
  // The drop the island went into, gone: a new motion starts from the island as it is.
  function popIsle() {
    isleEl?.getAnimations().forEach((a) => a.cancel())
    play(isleEl, [{ transform: 'translateY(-3px) scale(.3)', opacity: 0 }, { opacity: 1, offset: 0.25 }, { transform: 'none', opacity: 1 }], { duration: 560, easing: SPRING })
  }
  function flyOn(now: number) {
    if (!flight || !mapDrop) return
    if (flight.phase === 'gather' && mapDrop.near(flight.drop, 1.5)) {
      flight.phase = 'fly'
      mapDrop.to(flight.land, now, paces(mapDrop.box, flight.land, 0.38, 0.42), 0.06)
      mapDrop.kick(-380, now)
    } else if (flight.phase === 'fly' && mapDrop.near(flight.land, 2)) {
      flight.phase = 'spread'
      mapDrop.to(flight.to, now, [0.4, 0.4, 0.4, 0.4], 0.04)
      isleAt = flight.id
      popIsle()
    } else if (flight.phase === 'spread' && mapDrop.near(flight.to, 0.5)) flight = undefined
  }
  $effect(() => {
    const id = card.checked
    const s = mapped.find((m) => m.id === id)
    if (!mapInk) return
    if (!s) {
      // No screen of the island's is plugged in: no ink, and the island on the main screen.
      flight = undefined
      mapDrop?.jump([0, 0, 0, 0])
      mapInk.style.clipPath = clip([0, 0, 0, 0], 0)
      inkedScreen = id
      isleAt = card.island
      isleEl?.getAnimations().forEach((a) => a.cancel())
      return
    }
    const to = screenBox(s)
    mapDrop ??= new Ink(to, (box, now) => {
      if (mapInk) mapInk.style.clipPath = clip(lifted(box), corner(box[2] - box[0], box[3] - box[1], 7))
      flyOn(now)
    })
    const from = mapped.find((m) => m.id === inkedScreen)
    const now = performance.now()
    if (id === inkedScreen && flight) {
      // The same screen, measured again: the flight keeps going to its new place.
      flight.land = dropAt(s)
      flight.to = to
      if (flight.phase === 'spread') mapDrop.to(to, now, [0.4, 0.4, 0.4, 0.4], 0.04)
    } else if (id === inkedScreen || !from || reduced) {
      flight = undefined
      mapDrop.jump(to)
      isleAt = id
      isleEl?.getAnimations().forEach((a) => a.cancel())
    } else if (flight) {
      // Picked again mid-flight: the drop turns there from where it is.
      flight = { phase: 'fly', drop: dropAt(from), land: dropAt(s), to, id }
      mapDrop.to(flight.land, now, paces(mapDrop.box, flight.land, 0.38, 0.42), 0.06)
    } else {
      flight = { phase: 'gather', drop: dropAt(from), land: dropAt(s), to, id }
      mapDrop.to(flight.drop, now, paces(mapDrop.box, flight.drop, 0.18, 0.24), 0)
      play(isleEl, [{ transform: 'none', opacity: 1 }, { transform: 'scale(.3)', opacity: 0 }], { duration: 160, easing: 'cubic-bezier(.4, 0, 1, 1)', fill: 'forwards' })
    }
    inkedScreen = id
  })
  // A click on the main screen goes back to following it, as before any choice.
  const pickScreen = (id: string) => {
    const screen = view.screens.find((s) => s.id === id)?.main ? null : id
    if (screen !== view.settings.screen) set({ screen })
  }
  // A screen and its choice answer each other: point at one, the other shows it.
  let hinted = $state('')
  const hintOf = (e: PointerEvent) => (e.target as HTMLElement).closest<HTMLElement>('[data-screen],[data-id]')
  const hint = (e: PointerEvent) => (hinted = hintOf(e)?.dataset.screen ?? hintOf(e)?.dataset.id ?? '')
  // Started with Windows: the island drops in from above its screen, as at every start.
  // Turned off in Task Manager, the Store's Sumi can't turn itself on again: it says where to.
  let refused = $state(false)
  function startup() {
    const on = !view.startup
    call('settings_startup', { on }).then(() => (refused = on && view.store && !view.startup))
    if (on)
      play(isleEl, [{ transform: 'translateY(-26px)', opacity: 0 }, { opacity: 1, offset: 0.2 }, { transform: 'none', opacity: 1 }], { duration: 640, easing: SPRING })
  }

  // --- Activités: each island stays, or tucks into a line at the top edge, and falls back as a bead ---

  const CX = 96
  const ISLAND: Box = [CX - 48, 7, CX + 48, 33]
  const GATHERED: Box = [CX - 11, 9, CX + 11, 31]
  const LINE: Box = [CX - 48, -3, CX + 48, 3]
  const BEAD: Box = [CX - 7, -1, CX + 7, 13]
  type Scene = { ink: Ink; content: HTMLElement; tucked: boolean; arrived: boolean; phase?: 'gather' | 'bead' }
  const scenes: Partial<Record<Chosen, Scene>> = {}
  function tuck(kind: Chosen, tucked: boolean) {
    const sc = scenes[kind]
    if (!sc) return
    sc.tucked = tucked
    sc.content.classList.toggle('back', !tucked)
    if (reduced) {
      sc.phase = undefined
      sc.ink.jump(tucked ? LINE : ISLAND)
      sc.content.classList.toggle('away', tucked)
      return
    }
    const now = performance.now()
    if (tucked) {
      sc.content.classList.add('away')
      sc.phase = 'gather'
      sc.ink.to(GATHERED, now, [0.3, 0.3, 0.3, 0.3], 0)
    } else {
      sc.phase = 'bead'
      sc.ink.to(BEAD, now, [0.3, 0.3, 0.3, 0.36], [0, 0, 0, 0.2])
    }
  }
  // Every island first shows, then those set to tuck themselves do, as after a rest.
  const scene = (kind: Chosen) => (shape: HTMLElement) => {
    const content = shape.nextElementSibling as HTMLElement
    const sc: Scene = {
      content,
      tucked: false,
      arrived: false,
      ink: new Ink(ISLAND, ([l, t, r, b], now) => {
        shape.style.clipPath = clip([l, t, r, b], Math.min(r - l, b - t) / 2)
        if (sc.phase === 'gather' && sc.ink.near(GATHERED, 1.5)) {
          sc.phase = undefined
          sc.ink.to(LINE, now, [0.4, 0.24, 0.4, 0.3], 0)
        } else if (sc.phase === 'bead' && sc.ink.near(BEAD, 1.5)) {
          sc.phase = undefined
          sc.ink.to(ISLAND, now, [0.46, 0.5, 0.46, 0.52], [0.26, 0.3, 0.26, 0.18])
          content.classList.remove('away')
        }
      }),
    }
    sc.ink.jump(ISLAND)
    scenes[kind] = sc
    const timer = setTimeout(
      () => {
        sc.arrived = true
        if (view.settings.tuck[kind] === 'tucks') tuck(kind, true)
      },
      reduced ? 0 : 700 + CHOSEN.indexOf(kind) * 90,
    )
    return () => {
      clearTimeout(timer)
      delete scenes[kind]
    }
  }
  $effect(() => {
    for (const kind of CHOSEN) {
      const tucked = view.settings.tuck[kind] === 'tucks'
      const sc = scenes[kind]
      if (sc?.arrived && sc.tucked !== tucked) tuck(kind, tucked)
    }
  })

  // --- Barre de commande: the island opens into the bar of the shortcut last touched; under it, its keys ---

  let shown = $state<Which>('bar')
  const BAR = $derived({
    bar: [GLYPHS.command[0], words.bar],
    clipboard: [ITEMS.clip, CLIPBOARD_WORDS[lang].search],
    capture: [CAPTURE, words.which.capture],
    actions: [ACTIONS, ACTION_WORDS[lang].search],
  } as const)
  const shownKeys = $derived(keysOf(view.keys[SHORTCUTS.indexOf(shown)] ?? undefined, lang))

  // The one being recorded, and what went wrong with the last try. Sumi lets go of its shortcuts meanwhile, so
  // pressing one of them reaches the window.
  let recording = $state<Which>()
  let problem = $state<{ which: Which; what: 'taken' | 'invalid' }>()

  function listen(which: Which) {
    shown = which
    if (recording === which) return stop()
    recording = which
    problem = undefined
    if (tauri) invoke('settings_record', { recording: true }).catch(console.error)
  }

  function stop() {
    if (!recording) return
    recording = undefined
    if (tauri) return invoke('settings_record', { recording: false }).catch(console.error)
  }

  async function record(e: KeyboardEvent) {
    const which = recording
    if (!which) return
    e.preventDefault()
    if (e.key === 'Escape' && !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey) return stop()
    const label = recorded(e)
    if (label === undefined) return
    if (label === false) {
      problem = { which, what: 'invalid' }
      return
    }
    await stop()
    // Another of Sumi's own would lose it without a word.
    if (view.keys.some((keys, i) => keys === label && SHORTCUTS[i] !== which)) {
      problem = { which, what: 'taken' }
      return
    }
    await set({ shortcuts: { ...view.settings.shortcuts, [which]: label } })
    if (view.settings.shortcuts[which] !== label) problem = { which, what: 'taken' }
  }

  // --- Presse-papiers: the history in the island; the highlight runs to the colour row as its format changes ---

  const SAMPLE_COLOUR: [number, number, number] = [224, 122, 95]
  let chipEl = $state<HTMLElement>()
  let highlight: Ink | undefined
  let highlighted = DEFAULTS.colour
  let down = 1
  const rows = (el: HTMLElement) => {
    highlighted = untrack(() => view.settings.colour)
    highlight = new Ink([0, 0, 468, 40], ([, t, , b]) => {
      el.style.clipPath = clip([0, t, 468, b], 20)
      if (chipEl) chipEl.style.transform = `translateY(${(down > 0 ? b - 34 : t + 6).toFixed(2)}px)`
    })
    highlight.jump([0, 0, 468, 40])
    return () => (highlight = undefined)
  }
  $effect(() => {
    const colour = view.settings.colour
    if (colour === highlighted || !highlight) return
    highlighted = colour
    const to: Box = [0, 40, 468, 80]
    if (reduced) return highlight.jump(to)
    down = to[1] >= highlight.box[1] ? 1 : -1
    // The edge it runs to leads and the other trails: it stretches and gathers, never bouncing.
    highlight.to(to, performance.now(), down > 0 ? [0.34, 0.34, 0.34, 0.22] : [0.22, 0.22, 0.22, 0.34], 0)
  })
  const weatherSky = $derived(sky(2, true, lang))

  // --- Choices: one ink per group that runs from the old choice to the new, stretched along its way ---

  // Where each button sits is read once when the ink sets off, so nothing is measured while it moves; each frame only
  // cuts the copies of the labels, thinner the faster the ink runs. A new layout, as another language, lays it again.
  type Group = { ink: Ink; value: string; at: [number, number][]; round: number; fills: HTMLElement[] }
  const groups = new WeakMap<HTMLElement, Group>()
  const inked = (value: string, ...layoutKeys: unknown[]) => {
    void layoutKeys
    return (el: HTMLElement) => {
      const radios = [...el.querySelectorAll<HTMLElement>('[role=radio]')]
      const radio = radios.find((r) => r.dataset.id === value)
      const fresh = !groups.has(el)
      const g: Group = groups.get(el) ?? {
        value,
        at: [],
        round: 15,
        fills: [],
        ink: new Ink([0, 0, 0, 0], ([l, t, r, b]) => {
          const speed = Math.abs(g.ink.edges[0].velocity + g.ink.edges[2].velocity) / 2
          const sq = Math.min((b - t) * 0.12, speed * 0.005)
          const round = Math.max(0, Math.min(g.round, (b - t) / 2) - sq)
          g.fills.forEach((f, i) => {
            const [x, y] = g.at[i]
            f.style.clipPath = clip([l - x + 1, t + sq - y, r - x + 1, b - sq - y], round)
          })
        }),
      }
      groups.set(el, g)
      g.fills = radios.map((r) => r.querySelector<HTMLElement>('.fill')!)
      g.at = radios.map((r) => [r.offsetLeft, r.offsetTop])
      const to: Box = radio ? [radio.offsetLeft, radio.offsetTop, radio.offsetLeft + radio.offsetWidth, radio.offsetTop + radio.offsetHeight] : [0, 0, 0, 0]
      if (radio) g.round = parseFloat(getComputedStyle(radio).borderTopLeftRadius)
      const moves = !fresh && value !== g.value && g.value !== '' && radio && !reduced
      g.value = radio ? value : ''
      if (moves) g.ink.to(to, performance.now(), paces(g.ink.box, to, 0.22, 0.36), 0.06)
      else g.ink.jump(to)
    }
  }

  // Radio groups move with the arrows, as Windows' own do.
  function arrows(e: KeyboardEvent, ids: readonly string[], value: string, pick: (id: string) => void) {
    const step = ({ ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 } as Record<string, number>)[e.key]
    if (!step) return
    e.preventDefault()
    const group = e.currentTarget as HTMLElement
    const next = ids[(ids.indexOf(value) + step + ids.length) % ids.length]
    pick(next)
    tick().then(() => group.querySelector<HTMLElement>(`[data-id="${next}"]`)?.focus())
  }

  // The knob stretches as it springs across, like a drop.
  const stretch = (e: MouseEvent) =>
    play((e.currentTarget as HTMLElement).querySelector('.knob i') ?? undefined, [{ transform: 'none' }, { transform: 'scaleX(1.45)', offset: 0.3 }, { transform: 'none' }], { duration: 380, easing: 'ease-out' })

  // --- Reset, with Undo for 6 s ---

  let undo = $state<{ settings: Settings; startup: boolean }>()
  let undoTimer: ReturnType<typeof setTimeout> | undefined
  let resetButton = $state<HTMLButtonElement>()

  async function reset() {
    clearTimeout(undoTimer)
    // The first press's: a second one would undo to the defaults.
    undo ??= { settings: view.settings, startup: view.startup }
    await set(DEFAULTS)
    if (!view.startup) await call('settings_startup', { on: true })
    clearTimeout(undoTimer)
    undoTimer = setTimeout(() => (undo = undefined), 6000)
  }

  async function back() {
    const before = undo
    if (!before) return
    undo = undefined
    clearTimeout(undoTimer)
    await set(before.settings)
    if (view.startup !== before.startup) await call('settings_startup', { on: before.startup })
    resetButton?.focus()
  }
</script>

<svelte:window bind:innerWidth={width} />

{#snippet toggle(on: boolean, labelledby: string, flip: () => void)}
  <button
    class="toggle"
    type="button"
    role="switch"
    aria-checked={on}
    aria-labelledby={labelledby}
    onclick={(e) => {
      flip()
      stretch(e)
    }}
  >
    <span class="fill" aria-hidden="true"></span>
    <span class="knob"><i></i></span>
  </button>
{/snippet}

{#snippet choice(
  labelledby: string,
  options: readonly { id: string; text: string; small?: string; lang?: string }[],
  value: string,
  pick: (id: string) => void,
  tall = false,
)}
  <div
    class="choice"
    class:tall
    role="radiogroup"
    tabindex="-1"
    aria-labelledby={labelledby}
    onkeydown={(e) => arrows(e, options.map((o) => o.id), value, pick)}
    {@attach inked(value, lang, width, options.length)}
  >
    {#each options as option, i (option.id)}
      <button
        type="button"
        role="radio"
        class:hint={tall && hinted === option.id}
        data-id={option.id}
        lang={option.lang}
        aria-checked={option.id === value}
        tabindex={option.id === value || (i === 0 && !options.some((o) => o.id === value)) ? 0 : -1}
        onclick={() => pick(option.id)}
      >
        <span>{option.text}</span>{#if option.small}<small>{option.small}</small>{/if}
        <span class="fill" aria-hidden="true"><span>{option.text}</span>{#if option.small}<small>{option.small}</small>{/if}</span>
      </button>
    {/each}
  </div>
{/snippet}

{#snippet glyph(d: string, units: number, size = 18)}
  <svg aria-hidden="true" width={size} height={size} viewBox="0 0 {units} {units}"><path {d} /></svg>
{/snippet}

<div class="window" class:still={reduced} {lang}>
  {#if ready}
    <header data-tauri-drag-region>
      <span class="brand"><img src={logo} alt="" width="16" height="16" />{words.title}</span>
      <span class="controls">
        <button type="button" aria-label={words.minimize} onclick={() => tauri && getCurrentWindow().minimize()}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10"><path d="M0 5.5h10" /></svg>
        </button>
        <button type="button" class="close" aria-label={words.close} onclick={() => tauri && getCurrentWindow().close()}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10"><path d="M.5.5l9 9M9.5.5l-9 9" /></svg>
        </button>
      </span>
    </header>

    <nav aria-label={words.title} class:placed bind:clientWidth={navWidth}>
      <span class="nav-track" style:clip-path={clip([layout.left, 0, layout.right, 48], 24)}></span>
      <ul>
        {#each PAGES as id, i (id)}
          <li>
            <button
              type="button"
              data-page={id}
              aria-current={page === id ? 'page' : undefined}
              title={words.pages[id]}
              style:transform="translateX({layout.xs[i]}px)"
              style:width="{layout.ws[i]}px"
              onclick={() => (page = id)}
            >
              {@render glyph(GLYPHS[id][0], GLYPHS[id][1])}<span class="sr">{words.pages[id]}</span>
            </button>
          </li>
        {/each}
      </ul>
      <!-- The satellite drop, under the ink so it merges by going into it. Then the ink, over the glyphs: the same
           glyphs in paper on ink, and the names, cut to the drop's shape. -->
      <span class="nav-bead" aria-hidden="true" bind:this={beadEl}></span>
      <span class="nav-ink" aria-hidden="true" bind:this={navInkEl}>
        {#each PAGES as id, i (id)}
          <span class="ni" class:named={named === id} style:transform="translateX({layout.xs[i]}px)">
            {@render glyph(GLYPHS[id][0], GLYPHS[id][1])}<b bind:clientWidth={names[id]}>{words.pages[id]}</b>
          </span>
        {/each}
      </span>
    </nav>

    <main>
      <div class="col">
        <div class="slot" style:height="{slotHeight}px">
          <div class="isl-ring" aria-hidden="true" bind:this={ringEl}></div>
          <div class="isl" bind:this={islEl}>
            {#key page}
              <div class="hero {page}" out:scale={LEAVE}>
                {#if page === 'general'}
                  <!-- The screens as Windows arranges them, for the mouse: the radios below stay what the keyboard
                       and screen readers use. -->
                  <div
                    class="map pc"
                    aria-hidden="true"
                    onpointerover={hint}
                    onpointerout={() => (hinted = '')}
                    onclick={(e) => {
                      const id = (e.target as HTMLElement).closest<HTMLElement>('[data-screen]')?.dataset.screen
                      if (id) pickScreen(id)
                    }}
                  >
                    {#each mapped as s (s.id)}
                      {#if standing(s)}
                        <span class="neck" style:left="{s.x + s.w / 2 - 2}px" style:top="{s.y + s.h + 1}px"></span>
                        <span class="foot" style:left="{s.x + s.w / 2 - 16}px" style:top="{s.y + s.h + 6}px"></span>
                      {/if}
                      <div
                        class="screen"
                        class:hint={hinted === s.id}
                        data-screen={s.id}
                        style:left="{s.x}px"
                        style:top="{s.y}px"
                        style:width="{s.w}px"
                        style:height="{s.h}px"
                      >
                        {#if s.band}<span class="band {s.band}"></span>{/if}
                        {#if s.main}<span class="main">{words.mapMain}</span>{/if}
                      </div>
                    {/each}
                    {#if isle}
                      {@const [x, y, w, h] = [isle.x - 5, isle.y - 5, isle.w + 10, isle.h + 10]}
                      <svg class="frame" class:on={view.settings.unshared} style:left="{x}px" style:top="{y}px" width={w} height={h}>
                        <path d="M0 10V0H10M{w - 10} 0H{w}V10M{w} {h - 10}V{h}H{w - 10}M10 {h}H0V{h - 10}" />
                      </svg>
                    {/if}
                    <!-- The ink, over the screens: the same screens in black on paper, cut to the drop's shape. -->
                    <div class="map-ink" bind:this={mapInk} style:--sky="{SKY}px">
                      {#each mapped as s (s.id)}
                        <div class="screen" style:left="{s.x}px" style:top="{s.y}px" style:width="{s.w}px" style:height="{s.h}px">
                          {#if s.band}<span class="band {s.band}"></span>{/if}
                          {#if s.main}<span class="main">{words.mapMain}</span>{/if}
                        </div>
                      {/each}
                    </div>
                    <!-- The island on its screen, greeting in the chosen language. -->
                    {#if isle}
                      <div
                        class="isle"
                        class:hollow={view.settings.unshared}
                        class:bare={isleAt !== card.checked}
                        bind:this={isleEl}
                        style:left="{isle.x + isle.w * isle.pill}px"
                        style:top="{isle.y + (isle.band === 'top' ? 9 : 5)}px"
                        style:--cut="{Math.max(0, (70 - helloWidth - 16) / 2)}px"
                      >
                        <span class="isle-bg"></span>
                        <span class="isle-ring"></span>
                        <span class="isle-w">
                          {#key words.hello}<span in:fly={ROLL_IN} out:fly={ROLL_OUT}>{words.hello}</span>{/key}
                        </span>
                        <span class="measure" bind:clientWidth={helloWidth}>{words.hello}</span>
                      </div>
                    {/if}
                  </div>
                {:else if page === 'activities'}
                  <div class="scenes">
                    {#each CHOSEN as kind, i (kind)}
                      <div class="scene pc" style:--i={i}>
                        <div class="desk">
                          <div class="tisle" {@attach scene(kind)}></div>
                          <div class="tc {kind}">
                            {#if kind === 'music'}
                              <span class="art"></span>
                              <span class="eq"><i style:height="6px"></i><i style:height="11px"></i><i style:height="8px"></i><i style:height="4px"></i></span>
                            {:else if kind === 'timer'}
                              <svg width="13" height="13" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 14a5.2 5.2 0 1 0 0-10.4A5.2 5.2 0 0 0 8 14zM8 6.4V9M6.4 1.8h3.2" /></svg>
                              <span>4:59</span>
                            {:else}
                              <span>14:32</span>
                            {/if}
                          </div>
                        </div>
                        <span class="lab">{words.chosen[kind]}</span>
                      </div>
                    {/each}
                  </div>
                {:else if page === 'command'}
                  <div class="bar pc">
                    <span class="roll">{#key shown}<span in:fly={ROLL_IN} out:fly={ROLL_OUT}>{@render glyph(BAR[shown][0], 16, 16)}</span>{/key}</span>
                    <span class="roll">{#key `${shown}${lang}`}<span in:fly={ROLL_IN} out:fly={ROLL_OUT}>{BAR[shown][1]}</span>{/key}</span>
                  </div>
                {:else if page === 'clipboard'}
                  {@const [on, kept] = view.clipboard}
                  <div class="clip" class:paused={!on}>
                    <div class="field pc">
                      {@render glyph(GLYPHS.command[0], 16, 16)}{CLIPBOARD_WORDS[lang].search}
                      <span class="count">{CLIPBOARD_WORDS[lang].count(kept ? 12 : 0)}</span>
                    </div>
                    {#if kept}
                      <div class="list" out:scale={LEAVE}>
                        <div class="hl" {@attach rows}></div>
                        <div class="crow pc" style:--i={1}>
                          {@render glyph(ITEMS.link, 16, 16)}<span>github.com<span class="dim">/Rateur/sumi/releases</span></span>
                        </div>
                        <div class="crow pc" style:--i={2}>
                          <span class="swatch"></span>
                          <span class="roll">{#key view.settings.colour}<span in:fly={ROLL_IN} out:fly={ROLL_OUT}>{formatted(SAMPLE_COLOUR, view.settings.colour)}</span>{/key}</span>
                        </div>
                        <div class="crow pc" style:--i={3}>{@render glyph(ITEMS.text, 16, 16)}<span>{words.sample}</span></div>
                        <span class="chip" bind:this={chipEl}>{CLIPBOARD_WORDS[lang].actions.paste} ↵</span>
                      </div>
                    {:else}
                      <span class="fresh pc">{CLIPBOARD_WORDS[lang].fresh}</span>
                    {/if}
                  </div>
                {:else if page === 'news'}
                  {#key told}
                    {#if told === 'sites' || told === 'pages' || told === 'folder' || told === 'files'}
                      <!-- A line typed in the bar, and what Enter does with it on its chip. -->
                      {@const typed = { sites: 'site', pages: 'page', folder: 'app', files: 'file' } as const}
                      {@const chip = { sites: 'site', pages: 'page', folder: 'folder', files: 'file' } as const}
                      {@const mark = { sites: ITEMS.link, pages: SLIDERS, folder: ITEMS.path, files: ITEMS.path }}
                      <div class="bar pc" out:scale={LEAVE}>
                        {@render glyph(mark[told], 16, 16)}<span>{words.news.sample[typed[told]]}</span>
                        <span class="sum">{words.news.chips[chip[told]]} ↵</span>
                      </div>
                    {:else}
                      <div class="bar pc" out:scale={LEAVE}>
                        {@render glyph(BAR[told][0], 16, 16)}<span>{BAR[told][1]}</span>
                      </div>
                    {/if}
                  {/key}
                {:else if page === 'weather'}
                  {#if view.weather}
                    <div class="peek pc" out:scale={LEAVE}>
                      {@render glyph(DRAWINGS[weatherSky.glyph], 24, 28)}
                      <span class="l1">14° · {weatherSky.word}</span>
                      <span class="l2">9° / 17°</span>
                      <span class="credit">Open-Meteo</span>
                    </div>
                  {:else}
                    <div class="launch pc">{@render glyph(DRAWINGS.cloud, 24)}{chip(undefined, 0, lang)}</div>
                  {/if}
                {/if}
              </div>
            {/key}
          </div>
          {#if page === 'command' || (page === 'news' && shortcut(told))}
            <div class="keys">
              {#key `${shown}${shownKeys?.join()}`}
                {#each shownKeys ?? [words.none] as key, k (k)}<kbd style:--i={k}>{key}</kbd>{/each}
              {/key}
            </div>
          {:else if page === 'about'}
            <span class="drop"></span>
          {/if}
        </div>

        <div class="stack" bind:this={stackEl}>
          {#key page}
            <section out:scale={LEAVE} aria-labelledby="title-{page}">
              <h1 id="title-{page}" class="sr" tabindex="-1">{words.pages[page]}</h1>

              {#if page === 'general'}
                <div class="panel">
                  <div class="row stack-row">
                    <span class="text">
                      <span id="screen" class="title">{words.screen}</span>
                      {#key card.line}<span class="caption" in:fly={ROLL_IN}>{words.lines[card.line]}</span>{/key}
                    </span>
                    {#if card.offers}
                      <div class="screens" role="none" onpointerover={hint} onpointerout={() => (hinted = '')}>
                        {@render choice(
                          'screen',
                          view.screens.map((s) => {
                            const [text, small] = screenName(s, view.screens, lang)
                            return { id: s.id, text, small }
                          }),
                          card.checked,
                          pickScreen,
                          true,
                        )}
                      </div>
                    {/if}
                  </div>
                  <div class="row">
                    <span class="text">
                      <span id="startup" class="title">{words.startup}</span>
                      <span class="caption" role="status">{refused ? words.startupRefused : ''}</span>
                    </span>
                    {@render toggle(view.startup, 'startup', startup)}
                  </div>
                  <div class="row">
                    <span id="language" class="title">{words.language}</span>
                    {@render choice(
                      'language',
                      [
                        { id: 'system', text: words.languages.system },
                        { id: 'en', text: 'English', lang: 'en' },
                        { id: 'fr', text: 'Français', lang: 'fr' },
                      ],
                      view.settings.language,
                      (id) => set({ language: id as Settings['language'] }),
                    )}
                  </div>
                  <div class="row">
                    <span class="text">
                      <span id="unshared" class="title">{words.unshared}</span>
                      <span class="caption">{words.unsharedFor}</span>
                    </span>
                    {@render toggle(view.settings.unshared, 'unshared', () => set({ unshared: !view.settings.unshared }))}
                  </div>
                </div>
              {:else if page === 'activities'}
                <h2>{words.atRestTitle}</h2>
                <p class="intro">{words.atRest}</p>
                <div class="panel">
                  {#each CHOSEN as kind (kind)}
                    <div class="row">
                      <span id="rest-{kind}" class="title">{words.chosen[kind]}</span>
                      {@render choice(
                        `rest-${kind}`,
                        [
                          { id: 'stays', text: words.rests.stays },
                          { id: 'tucks', text: words.rests.tucks },
                        ],
                        view.settings.tuck[kind],
                        (id) => set({ tuck: { ...view.settings.tuck, [kind]: id } }),
                      )}
                    </div>
                  {/each}
                </div>
                <p class="note">{words.always}</p>
                <h2>{words.timer}</h2>
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span id="chime" class="title">{words.chime}</span>
                      <span class="caption">{words.chimeFor}</span>
                    </span>
                    {@render toggle(view.settings.chime, 'chime', () => set({ chime: !view.settings.chime }))}
                  </div>
                </div>
                <h2>{words.battery}</h2>
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span id="low" class="title">{words.low}</span>
                      <span class="caption">{words.lowFor}</span>
                    </span>
                    {@render choice(
                      'low',
                      LOWS.map((level) => ({ id: String(level), text: percent(level) })),
                      String(view.settings.low),
                      (id) => set({ low: Number(id) as Settings['low'] }),
                    )}
                  </div>
                </div>
                <h2>{words.temperatures}</h2>
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span id="heat" class="title">{words.heat}</span>
                      <span class="caption">{words.heatFor}</span>
                    </span>
                    {@render toggle(view.settings.heat, 'heat', () => set({ heat: !view.settings.heat }))}
                  </div>
                  {#if view.settings.heat}
                    <div class="row stack-row later" out:scale={LEAVE}>
                      <span class="text">
                        <span id="hot" class="title">{words.hot}</span>
                        <span class="caption">{words.hotFor}</span>
                      </span>
                      <div class="start">
                        {@render choice(
                          'hot',
                          [
                            { id: 'own', text: words.recommended },
                            ...HOTS.map((hot) => ({ id: String(hot), text: degrees(hot) })),
                          ],
                          String(view.settings.hot ?? 'own'),
                          (id) => set({ hot: id === 'own' ? null : (Number(id) as Settings['hot']) }),
                        )}
                      </div>
                    </div>
                  {/if}
                </div>
              {:else if page === 'command'}
                <h2>{words.shortcuts}</h2>
                <div class="panel">
                  {#each SHORTCUTS as which, i (which)}
                    {@const keys = keysOf(view.keys[i] ?? undefined, lang)}
                    <div class="row">
                      <span class="text">
                        <span class="title">{words.which[which]}</span>
                        {#if recording === which}
                          <span class="caption">{words.escape}</span>
                        {/if}
                        {#if problem?.which === which}
                          <span class="caption problem" role="alert">{words[problem.what]}</span>
                        {/if}
                      </span>
                      <button
                        type="button"
                        class="recorder"
                        aria-label={recording === which
                          ? words.press
                          : `${words.which[which]}${words.colon}${keys?.join(' + ') ?? words.none}`}
                        onclick={() => listen(which)}
                        onkeydown={record}
                        onblur={stop}
                      >
                        {#if recording === which}
                          <span class="press">{words.press}</span>
                        {:else if keys}
                          {#each keys as key, k (k)}<kbd>{key}</kbd>{/each}
                        {:else}
                          <span class="none">{words.none}</span>
                        {/if}
                      </button>
                    </div>
                  {/each}
                </div>
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span id="habits" class="title">{words.habits}</span>
                      <span class="caption">{words.habitsFor}</span>
                    </span>
                    {@render toggle(view.settings.habits, 'habits', () => set({ habits: !view.settings.habits }))}
                  </div>
                  <div class="row">
                    <span class="text">
                      <span id="files" class="title">{words.files}</span>
                      <span class="caption">{words.filesFor}</span>
                    </span>
                    {@render toggle(view.settings.files, 'files', () => set({ files: !view.settings.files }))}
                  </div>
                </div>
              {:else if page === 'clipboard'}
                {@const [on, kept] = view.clipboard}
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span class="title">{words.history}</span>
                      <span class="caption">{on ? words.on : words.off}</span>
                    </span>
                    {#if on}
                      <button type="button" class="button" onclick={() => thenName('pause')}>{words.pause}</button>
                    {/if}
                  </div>
                  {#if kept}
                    <div class="row">
                      <span class="text">
                        <span class="title">{words.clearAll}</span>
                        <span class="caption">{words.cleared}</span>
                      </span>
                      <button type="button" class="button" onclick={() => thenName('clear')}>{words.clear}</button>
                    </div>
                  {/if}
                  <div class="row">
                    <span class="text">
                      <span id="format" class="title">{words.format}</span>
                      <span class="caption">{words.formatFor}</span>
                    </span>
                    {@render choice(
                      'format',
                      FORMATS.map((id) => ({ id, text: id.toUpperCase() })),
                      view.settings.colour,
                      (id) => set({ colour: id as Settings['colour'] }),
                    )}
                  </div>
                </div>
              {:else if page === 'news'}
                <h2>{words.news.title(NEWS.release[lang])}</h2>
                <div class="panel">
                  {#each NEWS.items as item (item)}
                    {@const [title, line] = words.news.items[item]}
                    <div class="row" role="group" onpointerenter={() => tell(item)}>
                      <span class="text">
                        <span class="title">{title}</span>
                        <span class="caption">{line}</span>
                      </span>
                    </div>
                  {/each}
                </div>
                <h2>{words.news.start}</h2>
                <div class="panel">
                  {#each SHORTCUTS as which, i (which)}
                    {@const keys = keysOf(view.keys[i] ?? undefined, lang)}
                    <div class="row" role="group" onpointerenter={() => tell(which)}>
                      <span class="title">{words.which[which]}</span>
                      <span class="caps">{#each keys ?? [words.none] as key, k (k)}<kbd>{key}</kbd>{/each}</span>
                      <button type="button" class="button" disabled={!keys} onfocus={() => tell(which)} onclick={() => tryIt(which)}
                        >{words.news.try}</button
                      >
                    </div>
                  {/each}
                  <div class="row">
                    <span class="title">{WELCOME[lang].menu}</span>
                  </div>
                </div>
              {:else if page === 'weather'}
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span class="title">{words.city}</span>
                      <span class="caption">{view.weather ? words.kept : words.nothing}</span>
                    </span>
                    {#if view.weather}
                      <button type="button" class="button" onclick={() => thenName('forget')}>{words.forget}</button>
                    {/if}
                  </div>
                </div>
              {:else}
                <div class="panel">
                  <div class="row about">
                    <img class="logo" src={logo} alt="" width="40" height="40" />
                    <span class="text">
                      <span class="title strong">Sumi {view.version}</span>
                      <span class="caption">{words.licence}</span>
                    </span>
                  </div>
                </div>
                <div class="panel">
                  <div class="row">
                    <span class="text">
                      <span class="title">{words.updates.title}</span>
                      <span class="caption" role="status">
                        {view.store
                          ? words.updates.store
                          : updating === 'installing'
                            ? words.updates.installing(got)
                            : updating && updating !== 'checking'
                              ? words.updates[updating]
                              : view.update
                                ? words.updates.found(view.update)
                                : updating === 'checking'
                                  ? words.updates.checking
                                  : view.settings.updates
                                    ? words.updates.daily
                                    : words.updates.asked}
                      </span>
                    </span>
                    {#if view.update && updating !== 'installing'}
                      <button type="button" class="button" onclick={installNow}>{words.updates.install}</button>
                    {:else if !view.update && !view.store}
                      <button type="button" class="button" disabled={updating === 'checking'} onclick={checkNow}>{words.updates.check}</button>
                    {/if}
                  </div>
                  {#if !view.store}
                    <div class="row">
                      <span class="text">
                        <span id="updates" class="title">{words.updates.auto}</span>
                        <span class="caption">{words.updates.autoFor}</span>
                      </span>
                      {@render toggle(view.settings.updates, 'updates', () => set({ updates: !view.settings.updates }))}
                    </div>
                  {/if}
                </div>
                <div class="panel links">
                  {#each LINKS as act (act)}
                    <button type="button" class="link" onclick={() => call('settings_act', { act })}>
                      {words[act]}
                      <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12"><path d="M4 2h6v6M10 2L3 9" /></svg>
                    </button>
                  {/each}
                </div>
                <div class="panel">
                  <div class="row">
                    <span class="title">{words.reset}</span>
                    <button type="button" class="button" bind:this={resetButton} onclick={reset}>{words.resetButton}</button>
                  </div>
                </div>
              {/if}
            </section>
          {/key}
        </div>
      </div>
    </main>

    <div class="status" role="status">
      {#if undo}
        <div class="toast" out:scale={LEAVE}>
          <span>{words.done}</span>
          <button type="button" onclick={back}>{words.undo}</button>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  /* The island, opened: black panels with the island's roundness, on paper in light and on night in dark. Only
     transform, opacity and small clips move, and only while something changes. */
  .window {
    --paper: #e8e1d3;
    --track: #dad1bf;
    --text: #0b0b0f;
    --text2: #565046;
    --hover: rgb(11 11 15 / 0.06);
    --ink: #000;
    --on: #e9e3d5;
    --on2: rgb(233 227 213 / 0.64);
    --on3: rgb(233 227 213 / 0.3);
    --on4: rgb(233 227 213 / 0.08);
    --ring: transparent;
    --screen: #e9e3d5;
    --key: #f0eadd;
    --key-edge: rgb(11 11 15 / 0.16);
    --key-text: #0b0b0f;
    --focus: var(--text);
    --settle: cubic-bezier(0.2, 0, 0, 1);
    --spring: linear(0, 0.06 2%, 0.23 5%, 0.5 9.6%, 0.77 15%, 0.93 21%, 1.02 28%, 1.04 34%, 1.03 42%, 1.005 55%, 0.998 70%, 1);
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    background: var(--paper);
    color: var(--text);
    font: 14px/20px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    font-variant-numeric: tabular-nums;
    -webkit-font-smoothing: antialiased;
  }

  /* Night: the window is warm ink, the panels the island's pure black, set apart by a hairline. */
  @media (prefers-color-scheme: dark) {
    .window {
      --paper: #131210;
      --track: #201e1b;
      --text: #e9e3d5;
      --text2: #a49f94;
      --hover: rgb(233 227 213 / 0.07);
      --ring: rgb(233 227 213 / 0.075);
      --screen: #d9d2c2;
      --key: #23211d;
      --key-edge: rgb(233 227 213 / 0.15);
      --key-text: #e9e3d5;
    }
  }

  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
  }

  button {
    font: inherit;
    color: inherit;
    background: none;
    border: 0;
    padding: 0;
    margin: 0;
    cursor: pointer;
    text-align: inherit;
  }

  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  svg path {
    vector-effect: non-scaling-stroke;
  }

  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  header {
    flex: none;
    display: flex;
    justify-content: space-between;
    align-items: center;
    height: 40px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-left: 16px;
    font-size: 12px;
    color: var(--text2);
    pointer-events: none;
  }

  .controls {
    display: flex;
    align-self: stretch;
  }

  .controls button {
    display: grid;
    place-items: center;
    width: 46px;
  }

  .controls button:hover {
    background: var(--hover);
  }

  .controls .close:hover {
    background: #c42b1c;
    color: #fff;
  }

  .controls svg {
    stroke-width: 1;
  }

  /* --- The nav: a pill of glyphs; the page you are on is a black capsule that says its name --- */
  nav {
    position: relative;
    flex: none;
    height: 48px;
    margin-top: 4px;
  }

  .nav-track,
  .nav-ink {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .nav-track {
    background: var(--track);
  }

  .nav-ink {
    background: var(--ink);
    color: var(--on);
    clip-path: xywh(0 0 0 0);
  }

  nav ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  nav button {
    position: absolute;
    left: 0;
    top: 4px;
    height: 40px;
    border-radius: 20px;
    display: flex;
    align-items: center;
    padding-left: 11px;
    box-sizing: border-box;
    color: var(--text2);
  }

  nav button:not([aria-current]):hover {
    background: var(--hover);
    color: var(--text);
  }

  .ni {
    position: absolute;
    left: 0;
    top: 4px;
    height: 40px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding-left: 11px;
    white-space: nowrap;
  }

  .ni b {
    font: 600 13px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    opacity: 0;
    transform: translateX(-6px);
    transition:
      opacity 0.09s,
      transform 0.09s;
  }

  .ni.named b {
    opacity: 1;
    transform: none;
    transition:
      opacity 0.26s var(--settle) 0.05s,
      transform 0.34s var(--settle) 0.05s;
  }

  .placed .nav-track {
    transition: clip-path 0.46s var(--spring);
  }

  .placed button,
  .placed .ni {
    transition: transform 0.46s var(--spring);
  }

  .nav-bead {
    position: absolute;
    left: 0;
    top: 18px;
    width: 12px;
    height: 12px;
    margin-left: -6px;
    border-radius: 6px;
    background: var(--ink);
    pointer-events: none;
    transform: scale(0);
  }

  /* --- The page --- */
  main {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable both-edges;
    padding: 16px 0 24px;
    box-sizing: border-box;
  }

  .col {
    width: 640px;
    margin: 0 auto;
  }

  .slot {
    position: relative;
  }

  /* The page that leaves and the one that comes share their place. */
  .stack {
    display: grid;
  }

  .stack > section {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
  }

  /* What a page shows comes in a beat after the island starts, one after the other. */
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }

  @keyframes grow {
    from {
      opacity: 0;
      transform: scale(0.9);
    }
  }

  section > * {
    animation: rise 0.36s var(--settle) backwards;
    animation-delay: calc(80ms + var(--n, 0) * 40ms);
  }

  section > :nth-child(3) {
    --n: 1;
  }

  section > :nth-child(4) {
    --n: 2;
  }

  section > :nth-child(5) {
    --n: 3;
  }

  section > :nth-child(6) {
    --n: 4;
  }

  section > :nth-child(n + 7) {
    --n: 5;
  }

  .pc {
    animation: grow 0.28s var(--settle) backwards;
    animation-delay: calc(50ms + var(--i, 0) * 35ms);
  }

  .later {
    animation: rise 0.3s var(--settle) backwards;
  }

  /* The island under the nav, opened into what the page changes: one black layer, cut to its shape. */
  .isl,
  .isl-ring {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 2;
    width: 640px;
    height: 200px;
    pointer-events: none;
  }

  .isl {
    background: var(--ink);
    color: var(--on);
    clip-path: xywh(254px 0 132px 34px round 17px);
    --focus: var(--on);
  }

  .isl-ring {
    background: var(--ring);
  }

  .hero {
    position: absolute;
    inset: 0;
    pointer-events: auto;
  }

  /* Panels: the island's black, its 28 px corners, rows split by a hairline. */
  .panel {
    background: var(--ink);
    color: var(--on);
    border-radius: 28px;
    box-shadow: 0 0 0 1px var(--ring);
    padding: 4px 0;
    --focus: var(--on);
  }

  .panel + .panel {
    margin-top: 10px;
  }

  .row {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
    min-height: 56px;
    padding: 10px 22px;
    box-sizing: border-box;
  }

  .row + .row::before {
    content: '';
    position: absolute;
    top: 0;
    left: 22px;
    right: 22px;
    height: 1px;
    background: var(--on4);
  }

  /* The control wraps under its words only when they get too narrow, as with large text. */
  .row > .title,
  .row > .text {
    flex: 1 1 14em;
  }

  .stack-row {
    flex-direction: column;
    align-items: stretch;
    padding-top: 14px;
    padding-bottom: 14px;
  }

  .stack-row > .text {
    flex: none;
  }

  .start {
    align-self: flex-start;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .strong {
    font-weight: 600;
  }

  .caption {
    font-size: 12px;
    line-height: 16px;
    color: var(--on2);
  }

  .problem {
    color: var(--on);
    font-weight: 600;
  }

  h2 {
    margin: 22px 0 8px 22px;
    font: 600 13px/18px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--text2);
  }

  section > h2:nth-child(2) {
    margin-top: 4px;
  }

  .intro,
  .note {
    margin: 0 22px 10px;
    font-size: 12.5px;
    line-height: 18px;
    color: var(--text2);
  }

  .note {
    margin: 10px 22px 0;
  }

  /* Choices: one ink per group runs from the old choice to the new. The ink is a copy of each label cut to the same
     shape; each copy reaches 1 px past its button, so the gap between two never shows through. */
  .choice {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--on4);
  }

  .choice [role='radio'] {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 30px;
    padding: 0 14px;
    border-radius: 999px;
    font-size: 13px;
    white-space: nowrap;
    transition: transform 0.3s var(--spring);
  }

  .choice [role='radio']:hover,
  .choice [role='radio'].hint {
    background: var(--on4);
  }

  .choice [role='radio']:active {
    transform: scale(0.96);
    transition-duration: 0.12s;
  }

  .fill {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: var(--on);
    color: #0b0b0f;
  }

  .choice .fill {
    left: -1px;
    right: -1px;
    display: inherit;
    flex-direction: inherit;
    align-items: inherit;
    justify-content: inherit;
    padding: 0 15px;
    clip-path: xywh(0 0 0 0);
  }

  .choice.tall {
    border-radius: 26px;
  }

  .choice.tall [role='radio'] {
    flex: 1;
    flex-direction: column;
    align-items: flex-start;
    min-height: 44px;
    padding: 0 18px;
    border-radius: 22px;
  }

  .choice.tall .fill {
    padding: 0 19px;
  }

  .choice small {
    font-size: 11.5px;
    line-height: 15px;
    opacity: 0.62;
  }

  /* Toggles: a capsule; on, the ink floods out of the knob, a black drop that springs across; off, it drains back. */
  .toggle {
    position: relative;
    flex: none;
    width: 46px;
    height: 26px;
    border-radius: 13px;
    overflow: hidden;
    box-shadow: inset 0 0 0 1.5px var(--on3);
  }

  /* A 76 px drop, centred on the knob off (13, 13) and on (33, 13), wide enough to cover the track from there. */
  .toggle .fill {
    left: -25px;
    top: -25px;
    width: 76px;
    height: 76px;
    border-radius: 50%;
    transform: scale(0);
    transition: transform 0.22s cubic-bezier(0.4, 0, 1, 1);
  }

  .toggle[aria-checked='true'] .fill {
    transform: translateX(20px) scale(1);
    transition: transform 0.46s cubic-bezier(0.1, 0.6, 0.3, 1);
  }

  .knob {
    position: absolute;
    left: 5px;
    top: 5px;
    width: 16px;
    height: 16px;
    transition: transform 0.5s var(--spring);
  }

  .knob i {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 8px;
    background: #000;
    box-shadow: inset 0 0 0 1.5px var(--on2);
  }

  .toggle[aria-checked='true'] .knob {
    transform: translateX(20px);
  }

  .button {
    min-height: 32px;
    padding: 0 16px;
    border-radius: 999px;
    font-size: 13px;
    box-shadow: inset 0 0 0 1px var(--on3);
    transition: transform 0.3s var(--spring);
  }

  .button:hover,
  .recorder:hover,
  .link:hover {
    background: var(--on4);
  }

  .button:active {
    transform: scale(0.96);
    transition-duration: 0.12s;
  }

  kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 26px;
    height: 26px;
    box-sizing: border-box;
    padding: 0 8px;
    border-radius: 8px;
    font: 600 12px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    background: #1b1a18;
    color: var(--on);
    box-shadow:
      inset 0 0 0 1px rgb(233 227 213 / 0.16),
      inset 0 -2px 0 rgb(233 227 213 / 0.16);
  }

  .recorder {
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 34px;
    padding: 0 4px;
    border-radius: 12px;
  }

  .press {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 12px;
    border-radius: 14px;
    box-shadow: inset 0 0 0 1px var(--on3);
    font-size: 12px;
    color: var(--on2);
  }

  .press::before {
    content: '';
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: var(--on);
  }

  .none {
    padding: 0 6px;
    font-size: 13px;
    color: var(--on2);
  }

  .links {
    padding: 4px 8px;
  }

  .link {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    min-height: 46px;
    padding: 0 14px;
    box-sizing: border-box;
    border-radius: 22px;
  }

  .link + .link {
    margin-top: 2px;
  }

  .about {
    gap: 14px;
  }

  /* A hairline, so the black tile shows on black. */
  .brand img,
  .logo {
    flex: none;
    border-radius: 4px;
    box-shadow: 0 0 0 1px var(--ring);
  }

  .logo {
    border-radius: 10px;
    box-shadow: 0 0 0 1px rgb(233 227 213 / 0.14);
  }

  /* --- Général: the screens; the island's is filled with paper ink --- */
  .map {
    position: absolute;
    left: 14px;
    top: 14px;
    width: 612px;
    height: 150px;
  }

  .neck,
  .foot {
    position: absolute;
    pointer-events: none;
    background: rgb(233 227 213 / 0.2);
  }

  .neck {
    width: 4px;
    height: 6px;
  }

  .foot {
    width: 32px;
    height: 3px;
    border-radius: 2px;
  }

  .screen {
    position: absolute;
    box-sizing: border-box;
    border-radius: 7px;
    display: grid;
    place-items: center;
    container-type: size;
    box-shadow: inset 0 0 0 1px var(--on3);
    background: rgb(233 227 213 / 0.035);
    color: var(--on2);
    font-size: 11px;
    cursor: pointer;
  }

  .map > .screen:hover,
  .map > .screen.hint {
    box-shadow: inset 0 0 0 1px var(--on2);
  }

  /* The taskbar, on the edge Windows gives it. */
  .band {
    position: absolute;
    background: currentColor;
    opacity: 0.35;
  }

  .band.bottom,
  .band.top {
    left: 0;
    right: 0;
    height: 4px;
  }

  .band.left,
  .band.right {
    top: 0;
    bottom: 0;
    width: 4px;
  }

  .band.bottom {
    bottom: 0;
    border-radius: 0 0 7px 7px;
  }

  .band.top {
    top: 0;
    border-radius: 7px 7px 0 0;
  }

  .band.left {
    left: 0;
    border-radius: 7px 0 0 7px;
  }

  .band.right {
    right: 0;
    border-radius: 0 7px 7px 0;
  }

  @container (width < 64px) or (height < 40px) {
    .main {
      display: none;
    }
  }

  .map-ink {
    position: absolute;
    left: 0;
    top: calc(-1 * var(--sky));
    width: 100%;
    height: calc(100% + var(--sky));
    background: var(--screen);
    clip-path: xywh(0 0 0 0);
    pointer-events: none;
  }

  .map-ink > .screen {
    margin-top: var(--sky);
    box-shadow: none;
    background: none;
    color: rgb(11 11 15 / 0.5);
  }

  .map-ink .band {
    opacity: 0.14;
  }

  /* The island on its screen, its width sprung to the word. */
  .isle {
    position: absolute;
    width: 70px;
    height: 17px;
    margin-left: -35px;
    pointer-events: none;
  }

  .isle-bg {
    position: absolute;
    inset: 0;
    border-radius: 9px;
    background: #000;
    clip-path: inset(0 var(--cut) round 9px);
    transition:
      clip-path 0.5s var(--spring),
      opacity 0.2s;
  }

  .bare .isle-bg {
    box-shadow: inset 0 0 0 1px var(--on3);
  }

  .isle-ring {
    position: absolute;
    inset: 0 var(--cut);
    border-radius: 9px;
    border: 1px dashed rgb(11 11 15 / 0.6);
    opacity: 0;
    transition: opacity 0.2s;
  }

  .isle-w,
  .roll {
    display: grid;
  }

  .isle-w {
    position: absolute;
    inset: 0;
    place-items: center;
    font: 600 10px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--on);
    transition: opacity 0.2s;
  }

  .isle-w > *,
  .roll > * {
    grid-area: 1 / 1;
  }

  .measure {
    position: absolute;
    visibility: hidden;
    font: 600 10px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    white-space: nowrap;
  }

  /* Hidden from screen shares: the island goes hollow and a capture frame closes round its screen. */
  .hollow .isle-bg {
    opacity: 0;
  }

  .hollow .isle-ring {
    opacity: 1;
  }

  .hollow .isle-w {
    opacity: 0.5;
    color: #0b0b0f;
  }

  .frame {
    position: absolute;
    pointer-events: none;
    overflow: visible;
    stroke: var(--on);
    stroke-width: 1.6;
    opacity: 0;
    transform: scale(1.08);
    transition:
      opacity 0.2s,
      transform 0.45s var(--spring);
  }

  .frame.on {
    opacity: 1;
    transform: none;
  }

  /* --- Activités: three bits of screen; the island stays, or tucks into a line --- */
  .scenes {
    position: absolute;
    left: 18px;
    top: 18px;
    display: flex;
    gap: 14px;
  }

  .scene {
    width: 192px;
  }

  .desk {
    position: relative;
    height: 80px;
    border-radius: 14px;
    background: var(--screen);
    overflow: hidden;
  }

  .desk::before {
    content: '';
    position: absolute;
    left: 12px;
    top: 44px;
    width: 60%;
    height: 6px;
    border-radius: 3px;
    background: rgb(11 11 15 / 0.07);
    box-shadow: 0 13px 0 rgb(11 11 15 / 0.05);
  }

  .tisle {
    position: absolute;
    inset: 0;
    background: #000;
    clip-path: xywh(48px 7px 96px 26px round 13px);
  }

  .tc {
    position: absolute;
    left: 48px;
    top: 7px;
    width: 96px;
    height: 26px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 11px;
    box-sizing: border-box;
    font: 600 11px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--on);
    transition: opacity 0.1s;
  }

  .tc.timer {
    color: #fbbf24;
  }

  .tc.time {
    justify-content: center;
  }

  .tc:global(.away) {
    opacity: 0;
  }

  .tc:global(.back) {
    transition: opacity 0.28s var(--settle) 0.14s;
  }

  .art {
    width: 14px;
    height: 14px;
    border-radius: 4px;
    background: #7d6a52;
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.12);
  }

  .eq {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 12px;
  }

  .eq i {
    width: 2px;
    border-radius: 1px;
    background: var(--on);
  }

  .lab {
    display: block;
    margin-top: 9px;
    text-align: center;
    font-size: 12px;
    color: var(--on2);
  }

  /* --- Barre de commande, Presse-papiers, Météo: the island's own content, at its own size --- */
  .bar {
    position: absolute;
    left: 80px;
    width: 480px;
    height: 44px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding-left: 16px;
    box-sizing: border-box;
    font: 500 15px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--on2);
  }

  .bar svg,
  .field svg,
  .crow svg {
    color: rgb(233 227 213 / 0.78);
  }

  .typed {
    color: var(--on);
  }

  .sum {
    margin: 0 8px 0 auto;
    height: 28px;
    display: flex;
    align-items: center;
    padding: 0 11px;
    border-radius: 14px;
    background: rgb(233 227 213 / 0.16);
    font: 600 12.5px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--on);
  }

  .keys {
    position: absolute;
    left: 0;
    right: 0;
    top: 58px;
    display: flex;
    justify-content: center;
    gap: 6px;
  }

  @keyframes key {
    from {
      opacity: 0;
      transform: translateY(-8px) scale(0.8);
    }
  }

  .keys kbd {
    min-width: 34px;
    height: 32px;
    padding: 0 11px;
    border-radius: 10px;
    font-size: 13px;
    background: var(--key);
    color: var(--key-text);
    box-shadow:
      inset 0 0 0 1px var(--key-edge),
      inset 0 -3px 0 var(--key-edge);
    animation: key 0.42s var(--settle) backwards;
    animation-delay: calc(40ms + var(--i) * 45ms);
  }

  .clip {
    position: absolute;
    left: 80px;
    width: 480px;
    height: 170px;
  }

  .field {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 44px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 18px;
    font: 500 15px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: rgb(233 227 213 / 0.45);
  }

  .count {
    margin-left: auto;
    font-size: 13px;
  }

  .list {
    position: absolute;
    left: 6px;
    top: 44px;
    width: 468px;
    height: 120px;
  }

  .hl {
    position: absolute;
    inset: 0;
    background: rgb(233 227 213 / 0.1);
    clip-path: xywh(0 0 468px 40px round 20px);
  }

  .crow {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 40px;
    padding: 0 12px;
    font: 500 14px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    white-space: nowrap;
  }

  .dim {
    color: rgb(233 227 213 / 0.55);
  }

  .swatch {
    width: 14px;
    height: 14px;
    margin: 0 1px;
    border-radius: 7px;
    background: #e07a5f;
    box-shadow: 0 0 0 1.5px rgb(233 227 213 / 0.28);
  }

  .chip {
    position: absolute;
    right: 6px;
    top: 0;
    height: 28px;
    display: flex;
    align-items: center;
    padding: 0 11px;
    border-radius: 14px;
    background: rgb(233 227 213 / 0.16);
    transform: translateY(6px);
    font: 600 12.5px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: var(--on);
  }

  .fresh {
    position: absolute;
    left: 18px;
    top: 58px;
    font: 500 13px/18px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: rgb(233 227 213 / 0.5);
  }

  .paused .list,
  .paused .field {
    opacity: 0.32;
    transition: opacity 0.25s;
  }

  .peek {
    position: absolute;
    left: 170px;
    width: 300px;
    height: 56px;
  }

  .peek svg {
    position: absolute;
    left: 16px;
    top: 14px;
    stroke-width: 1.6;
  }

  .l1 {
    position: absolute;
    left: 56px;
    top: 11px;
    font: 600 14px/18px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
  }

  .l2 {
    position: absolute;
    left: 56px;
    top: 29px;
    font: 500 13px/16px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: rgb(233 227 213 / 0.6);
  }

  .credit {
    position: absolute;
    right: 18px;
    top: 31px;
    font: 500 11px/14px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    color: rgb(233 227 213 / 0.5);
  }

  .launch {
    position: absolute;
    left: 220px;
    width: 200px;
    height: 34px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font: 500 13px/1 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
  }

  .caps {
    display: flex;
    gap: 4px;
  }

  .button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  /* --- À propos: the island, and the drop that splits off it, as in the mark --- */
  @keyframes fall {
    from {
      transform: translateY(-30px) scale(0.55);
    }
  }

  .drop {
    position: absolute;
    left: 307px;
    top: 44px;
    width: 26px;
    height: 26px;
    border-radius: 13px;
    background: var(--ink);
    box-shadow: 0 0 0 1px var(--ring);
    animation: fall 0.76s var(--spring) 0.14s backwards;
  }

  /* --- The undo toast: a small island at the bottom --- */
  @keyframes pop {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.6);
    }
    30% {
      opacity: 1;
    }
  }

  .status {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 18px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 5;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 14px;
    height: 38px;
    padding: 0 8px 0 18px;
    border-radius: 19px;
    background: #000;
    color: var(--on);
    font-size: 13px;
    box-shadow: 0 0 0 1px var(--ring);
    --focus: var(--on);
    animation: pop 0.56s var(--spring);
  }

  .toast button {
    height: 28px;
    padding: 0 12px;
    border-radius: 14px;
    font-weight: 600;
    background: rgb(233 227 213 / 0.14);
  }

  /* With reduced motion, changes are instant. */
  .still *,
  .still *::before {
    transition: none !important;
    animation: none !important;
  }

  @media (forced-colors: active) {
    .window {
      background: Canvas;
    }

    .panel,
    .choice,
    .toggle,
    .button,
    kbd,
    .nav-track {
      border: 1px solid CanvasText;
    }

    .fill,
    .nav-ink,
    .map-ink,
    .isl,
    .tisle {
      forced-color-adjust: none;
    }

    .fill,
    .nav-ink,
    .map-ink {
      background: Highlight;
      color: HighlightText;
    }

    nav button[aria-current] {
      outline: 2px solid Highlight;
    }
  }
</style>
