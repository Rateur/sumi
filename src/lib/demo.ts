import { isTauri } from '@tauri-apps/api/core'
import type { Listed } from '../components/Mark.svelte'
import { fold, langOf } from './intent'
import type { Activity } from './activities'
import type { Captured } from './capture'
import type { Player } from './music'
import type { Battery, Device, Power } from './power'
import type { Privacy, PrivacyApp } from './privacy'
import type { Part } from './thermal'
import type { Load } from './usage'
import { ended, isTimer, order, pause, resume } from './timers'
import type { Forecast } from './weather'

const SONGS = [
  { title: 'Midnight City', artist: 'M83', color: '#A78BFA' },
  { title: 'Intro', artist: 'The xx', color: '#F472B6' },
]

// A minute into a four-minute song, with every control on.
const playing = (id: string, title: string, artist: string): Player => ({
  id,
  title,
  artist,
  playing: true,
  canPlayPause: true,
  canNext: true,
  canPrevious: true,
  canSeek: true,
  endMs: 240_000,
  positionMs: 60_000,
  updatedMs: Date.now(),
  rate: 1,
})

// The site's examples bring their own song: `?title=…&artist=…&art=…&color=…`. The page is public, so outside dev
// only a frame on the site's own pages may set it: a shared link can't dress the island up.
const framed = (() => {
  try {
    return parent !== window && parent.location.origin === location.origin
  } catch {
    return false
  }
})()

// Only a trusted page (dev, or the site's own frame) may set the song. A second check behind that gate: the cover must
// come from the site, and the colour must be a colour.
export function songParams(search: string, origin: string, isColor: (value: string) => boolean, trusted: boolean) {
  if (!trusted) return {}
  const params = new URLSearchParams(search)
  const sameOrigin = (url: string) => {
    try {
      return new URL(url, origin).origin === origin
    } catch {
      return false
    }
  }
  const allowed: Record<string, (value: string) => boolean> = {
    title: () => true,
    artist: () => true,
    art: sameOrigin,
    color: isColor,
  }
  return Object.fromEntries(
    Object.entries(allowed).flatMap(([key, ok]) => {
      const value = params.get(key)
      return value !== null && ok(value) ? [[key, value]] : []
    }),
  )
}

const own = songParams(location.search, location.origin, (v) => CSS.supports('color', v), import.meta.env.DEV || framed)
const song = { ...SONGS[0], ...own }

// The command bar's stand-ins for Start's list: twelve apps, each with its monogram's color.
const fr = langOf(location.search, navigator.language) === 'fr'
const APPS: Listed[] = [
  { name: 'Discord', color: '#5865F2' },
  { name: 'Spotify', color: '#1DB954' },
  { name: 'Steam', color: '#2A475E' },
  { name: 'Visual Studio Code', color: '#007ACC' },
  { name: 'Google Chrome', color: '#DB4437' },
  { name: fr ? 'Paramètres' : 'Settings', color: '#6B7280' },
  { name: fr ? 'Explorateur de fichiers' : 'File Explorer', color: '#B7791F' },
  { name: fr ? 'Calculatrice' : 'Calculator', color: '#4B5563' },
  { name: 'Microsoft Teams', color: '#6264A7' },
  { name: 'Claude', color: '#D97757' },
  { name: 'Notes', color: '#A16207' },
  { name: 'Mail', color: '#0A66C2' },
]

// What the clipboard history's stand-in holds, newest first. Text only, as Sumi keeps it. Its paths stand in for
// files Rust would find on this PC. The site's scene goes one row down, to the link with trackers.
const PATHS = ['C:\\Users\\Camille\\Documents\\Sumi\\rapport-0.9.pdf', 'D:\\Photos\\2026\\Lyon']
const COPIED = [
  'https://github.com/Rateur/sumi/pull/94',
  'https://example.com/inscription?utm_source=newsletter&utm_medium=email',
  '#1E90FF',
  PATHS[1],
  fr ? 'Réunion jeudi 14 h, salle Lumière' : 'Meeting on Thursday at 2 pm, Lumière room',
  fr ? 'camille.martin@exemple.fr' : 'camille.martin@example.com',
  PATHS[0],
  fr
    ? 'const total = items.reduce(\n  (somme, i) => somme + i.prix,\n  0,\n)'
    : 'const total = items.reduce(\n  (sum, i) => sum + i.price,\n  0,\n)',
  '#FF6B4A',
  fr ? 'Merci pour le retour, je regarde ça demain matin.' : "Thanks for the feedback, I'll look at it tomorrow morning.",
  fr ? '4 rue de la République, 69002 Lyon' : '14 Mill Street, London SE1 2BA',
  '#2BB673',
]

// Devices that report their battery, as the lab's: the panel shows the first one, three or five of this PC. Three is
// the PC, a headset and a JBL speaker, one Windows doesn't show.
const DEVICES: Device[] = [
  { name: 'Casque UGREEN HiTune Max5', kind: 'headset', percent: 80 },
  { name: 'Enceinte JBL Flip 6', kind: 'speaker', percent: 45 },
  { name: 'Souris MX Master 3S', kind: 'mouse', percent: 52 },
  { name: 'Manette Xbox', kind: 'controller', percent: 15 },
]
// A speaker Windows gives no level for.
const JBL: Device = { name: 'JBL Go 4', kind: 'speaker', percent: null }
const pc = { percent: 64, plugged: false, minutes: 190, full: null, saver: false }
const SETS: Record<string, Battery> = {
  one: { ...pc, devices: [] },
  three: { ...pc, devices: DEVICES.slice(0, 2) },
  five: { ...pc, devices: DEVICES },
  unknown: { ...pc, devices: [DEVICES[0], DEVICES[2], JBL] },
}

// The parts the maintainer's laptop reads: its graphics card and two NVMe drives.
const PARTS: Part[] = [
  { name: 'NVIDIA GeForce RTX 4070 Laptop GPU', kind: 'gpu', celsius: 57, warning: 85 },
  { name: 'Samsung SSD 990 EVO Plus 1TB', kind: 'drive', celsius: 54, warning: 81 },
  { name: 'SAMSUNG MZVL21T0HCLR-00BH1', kind: 'drive', celsius: 48, warning: 81 },
]

// A second of that laptop's usage, which the demo keeps: 12 % of its processor, 9.8 of its 32 GB, its graphics card
// at 37 %, a drive at 3 % and 1.2 Mbit/s on its Wi-Fi.
const LOAD: Load = { cpu: 12, memory: [10_522_669_056, 34_157_150_208], gpu: 37, disk: 3, network: [1_200_000, 866_700_000] }

// Open-Meteo's forecast for Lyon, recorded on 20 November 2026 at 21:15 there, cut to that day's hours. The demo
// answers from it and never touches the network: Paris gets that morning, with rain at 14 h, and Oslo a clear night.
// Any other city is not found, and 'offline' cuts the network.
const LYON: Forecast = {
  current: { time: '2026-11-20T21:15', temperature_2m: 11.5, weather_code: 2, is_day: 0 },
  hourly: {
    time: Array.from({ length: 24 }, (_, h) => `2026-11-20T${String(h).padStart(2, '0')}:00`),
    precipitation_probability: [0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 3, 5, 25, 65, 38, 18, 20, 10, 8, 15, 10, 8, 8],
  },
  daily: {
    time: ['2026-11-20', '2026-11-21'],
    weather_code: [80, 80],
    temperature_2m_max: [14.3, 14.1],
    temperature_2m_min: [10.3, 9.4],
  },
}
const PLACES: Record<string, { name: string; latitude: number; longitude: number; forecast: Forecast }> = {
  lyon: { name: 'Lyon', latitude: 45.74906, longitude: 4.84789, forecast: LYON },
  paris: {
    name: 'Paris',
    latitude: 48.85341,
    longitude: 2.3488,
    forecast: { ...LYON, current: { ...LYON.current, time: '2026-11-20T11:15', temperature_2m: 12.4, is_day: 1 } },
  },
  oslo: {
    name: 'Oslo',
    latitude: 59.91273,
    longitude: 10.74609,
    forecast: { ...LYON, current: { ...LYON.current, temperature_2m: 1.6, weather_code: 0 } },
  },
}
let offline = false

// Answers as Open-Meteo would, a moment later, so the bar's fold shows.
async function recorded(url: string): Promise<unknown> {
  await new Promise((done) => setTimeout(done, 250))
  if (offline) throw new TypeError('Failed to fetch')
  const query = new URL(url).searchParams
  const name = query.get('name')
  const place = name === null ? undefined : PLACES[fold(name.trim())]
  if (name !== null) return place ? { results: [place] } : { generationtime_ms: 0.08 }
  return Object.values(PLACES).find((p) => String(p.latitude) === query.get('latitude'))?.forecast
}

const fakes: Record<string, () => Activity> = {
  call: () => ({ id: 'call', kind: 'call', mic: true, camera: true }),
  timer: () => ({ id: 'timer', kind: 'timer', endsAt: Date.now() + 25 * 60_000, total: 25 * 60_000 }),
  done: () => ({ id: 'done', kind: 'timer', endsAt: Date.now() + 3000, total: 3000 }),
  pasta: () => ({
    id: 'pasta',
    kind: 'timer',
    endsAt: Date.now() + 10 * 60_000,
    total: 10 * 60_000,
    label: fr ? 'pâtes' : 'pasta',
  }),
  long: () => ({ id: 'long', kind: 'timer', endsAt: Date.now() + 90 * 60_000, total: 90 * 60_000 }),
  music: () => ({ id: 'music', kind: 'music', ...song, player: playing('music', song.title, song.artist) }),
  video: () => ({
    id: 'video',
    kind: 'music',
    title: 'Lofi beats',
    artist: 'YouTube',
    color: '#F87171',
    player: playing('video', 'Lofi beats', 'YouTube'),
  }),
}

/** What a page that frames the island asks for: an action by name, or `type:<text>`, the bar's whole line. */
export function message(data: unknown, actions: readonly string[]): { type: string } | { action: string } | undefined {
  if (typeof data !== 'string') return
  if (data.startsWith('type:')) return { type: data.slice('type:'.length) }
  if (actions.includes(data)) return { action: data }
}

// Alt+arrow swipes the island into its line from that side.
const ARROWS: Record<string, string> = {
  ArrowUp: 'tuck-up',
  ArrowDown: 'tuck-down',
  ArrowLeft: 'tuck-left',
  ArrowRight: 'tuck-right',
}

const KEYS: Record<string, string> = {
  c: 'call',
  t: 'timer',
  d: 'done',
  m: 'music',
  M: 'sleep',
  v: 'video',
  p: 'peek',
  n: 'track',
  h: 'hover',
  e: 'expand',
  a: 'alert',
  f: 'fullscreen',
  k: 'mic',
  j: 'camera',
  u: 'mute',
  o: 'card',
  ',': 'press',
  '.': 'cancel',
  i: 'claude',
  b: 'bar',
  l: 'pasta',
  g: 'long',
  z: 'pause',
  w: 'welcome',
  r: 'tuck',
  y: 'plugged',
  x: 'low',
  q: 'device',
  Q: 'gone',
  s: 'batteries',
  V: 'clipboard',
  F: 'forget',
  C: 'capture',
  H: 'hot',
  T: 'temperatures',
}

/**
 * Dev only, in the browser. Each transition has a key and a name for `window.__sumiDemo.trigger(name)`:
 * C call, T timer, D a timer that ends in 3 s, L a timer with a name, G one over an hour, Z pause or resume the
 * timer that ends first, M music, Shift+M puts it to sleep in the bubble or wakes it ('sleep'), V a second player
 * (a second activity splits the bubble off, ending it merges it back; a click on the bubble swaps the two), P peek the song, N next song, H hover, E open or close, A alert, F fullscreen,
 * 'song-pause' pauses the song or plays it, comma press and period cancel the press (E releases it into the panel). B or Ctrl+Alt+Space opens the command
 * bar ('bar'; the Claude app takes Ctrl+Alt+Space when it runs), and I takes the Claude app away or brings it back ('claude'). Enter in the bar opens
 * nothing: the island only plays its answer. A framing page types in the bar with `type:<text>`, presses Enter with
 * 'enter', ↓ with 'down' and Tab with 'tab', and ends the timers with 'clear'. W plays the first-launch welcome from the drop ('welcome'), with the
 * shortcut `?shortcut=…` names: `Win+Alt+S` by default, `Alt+Shift+S`, or empty for none. `?lang=fr` or `?lang=en`
 * sets the island's language, as the site's pages do for their frames. R tucks the island into its line under the top
 edge, or brings it back ('tuck'). Alt+arrow swipes it in from that side ('tuck-up', 'tuck-down', 'tuck-left',
 'tuck-right'), as a wheel or touchpad swipe after the hover dwell, or a drag, does, and drains the open panel (E) up
 into the edge; a rest, a click, a scroll down or a pull down on the line brings it back. Y plugs the PC in ('plugged'),
 X runs its battery low ('low'), Q connects a speaker ('device') and Shift+Q disconnects it ('gone'), and S opens the batteries panel ('batteries'), as the
 bar's `batterie` and Enter do; 'one', 'three' and 'five' give it that many rings, 'mains' and 'saver' turn those on,
 'drain' takes the PC to 18 % and back, 'device-low' runs the controller low, 'jbl' connects a speaker without a level, 'late' connects it with the level
 it gives 8 s later, and 'unknown' adds it to the panel. Shift+H runs the graphics card hot ('hot'), and Shift+T opens
 the gauges panel with the PC's usage and temperatures ('temperatures'), as the bar's `température` and Enter do. `météo Lyon`, `Paris` or `Oslo` in the bar answers from
 recorded forecasts, never the network; 'weather' shows Lyon's peek without the bar, and 'offline' cuts the network or
 brings it back. Shift+V opens the clipboard history in the bar, as Win+Alt+V does ('clipboard'), on a stand-in of
 twelve items, and Shift+F forgets its yes ('forget'): the next Shift+V asks for it, and the yes keeps only the first.
 Shift+C starts the screen capture's pill, as Win+Alt+C does ('capture'), over a blue pixel; 'capture-colour' clicks it,
 'capture-text' draws a box and reads 42 words, 'capture-qr' a box with a link's QR code, and Esc cancels.
 */
export function demo(island: {
  activities: Activity[]
  privacy: Privacy
  peek: (id: string) => void
  hover: () => void
  expand: () => void
  card: () => void
  press: (down: boolean) => void
  alert: () => void
  fullscreen: () => void
  bar: () => void
  clipboard: () => void
  list: () => void
  offer: (version: string) => void
  install: () => void
  updating: (percent: number) => void
  capture: () => void
  captured: (captured: Captured) => void
  boxed: () => void
  pixel: (hex: string) => void
  kept: string[] | null
  holding: string
  paths: string[]
  welcome: () => void
  tuck: () => void
  swipe: (way: 'up' | 'down' | 'left' | 'right') => void
  power: (power: Power) => void
  batteries: () => void
  battery: Battery | undefined
  gauges: () => void
  thermal: Part[] | undefined
  load: Load
  forecast: (city: string) => void
  shortcut: string | undefined
  lookup: (url: string) => Promise<unknown>
  apps: Listed[]
  claudeApp: boolean
}) {
  const field = () => document.querySelector<HTMLInputElement>('.field')
  const key = (name: string) => field()?.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true }))
  const toggle = (fake: Activity) => {
    const others = island.activities.filter((a) => a.id !== fake.id)
    island.activities = others.length < island.activities.length ? others : [...others, fake]
  }
  const use = (fake: PrivacyApp) => {
    const { apps } = island.privacy
    const others = apps.filter((a) => a.name !== fake.name)
    island.privacy = { ...island.privacy, canMute: true, apps: others.length < apps.length ? others : [...others, fake] }
  }
  const actions: Record<string, () => void> = {
    mic: () => use({ name: 'Discord', mic: true, camera: false, sinceMs: Date.now() - 12 * 60_000 }),
    camera: () => use({ name: 'Microsoft Teams', mic: true, camera: true, sinceMs: Date.now() }),
    mute: () => (island.privacy = { ...island.privacy, canMute: true, muted: !island.privacy.muted }),
    ...Object.fromEntries(Object.entries(fakes).map(([name, fake]) => [name, () => toggle(fake())])),
    peek: () => island.peek('music'),
    track: () => {
      island.activities = island.activities.map((a) =>
        a.kind === 'music' ? { ...a, ...SONGS[a.title === SONGS[0].title ? 1 : 0] } : a,
      )
    },
    sleep: () => {
      island.activities = island.activities.map((a) => (a.kind === 'music' ? { ...a, asleep: !a.asleep } : a))
    },
    'song-pause': () => {
      island.activities = island.activities.map((a) =>
        a.kind === 'music' && a.player ? { ...a, player: { ...a.player, playing: !a.player.playing } } : a,
      )
    },
    pause: () => {
      const t = Date.now()
      const first = order(island.activities.filter(isTimer).filter((a) => !ended(a, t)), t)[0]
      if (!first) return
      island.activities = island.activities.map((a) =>
        a.id !== first.id || !isTimer(a) ? a : a.left === undefined ? pause(a, t) : resume(a, t),
      )
    },
    hover: island.hover,
    expand: island.expand,
    card: island.card,
    press: () => island.press(true),
    cancel: () => island.press(false),
    alert: island.alert,
    fullscreen: island.fullscreen,
    bar: island.bar,
    clipboard: island.clipboard,
    actions: island.list,
    // A newer Sumi, said on the island, then a click on it and the download's count, as the app shows them.
    update: () => island.offer('0.15.0'),
    install: () => {
      island.install()
      ;[24, 61, 100].forEach((percent, i) => setTimeout(() => island.updating(percent), 500 * (i + 1)))
    },
    forget: () => (island.kept = null),
    capture: () => {
      island.capture()
      island.pixel('#1E90FF')
    },
    'capture-colour': () => island.captured({ kind: 'colour', hex: '#1E90FF' }),
    // Rust reads the box once it is let go.
    'capture-text': () => {
      island.boxed()
      setTimeout(() => island.captured({ kind: 'text', words: 42 }), 900)
    },
    'capture-qr': () => {
      island.boxed()
      setTimeout(() => island.captured({ kind: 'link', host: 'example.com' }), 900)
    },
    // Through the field itself, so the chip answers and gives under the key as it does for a person. ↓ and Tab move
    // the clipboard history's highlight and turn its action.
    enter: () => key('Enter'),
    down: () => key('ArrowDown'),
    up: () => key('ArrowUp'),
    tab: () => key('Tab'),
    clear: () => (island.activities = island.activities.filter((a) => !isTimer(a))),
    welcome: island.welcome,
    tuck: island.tuck,
    'tuck-up': () => island.swipe('up'),
    'tuck-down': () => island.swipe('down'),
    'tuck-left': () => island.swipe('left'),
    'tuck-right': () => island.swipe('right'),
    plugged: () => island.power({ kind: 'plugged', percent: 64 }),
    low: () => island.power({ kind: 'low', percent: 20, minutes: 65 }),
    device: () => island.power({ kind: 'device', device: DEVICES[1] }),
    'device-low': () => island.power({ kind: 'deviceLow', device: DEVICES[3] }),
    gone: () => island.power({ kind: 'deviceGone', device: DEVICES[1] }),
    jbl: () => island.power({ kind: 'device', device: JBL }),
    // As Rust tells it: a speaker's peek waits for the level Sumi asks it for.
    late: () => setTimeout(() => island.power({ kind: 'device', device: { ...JBL, percent: 64 } }), 8000),
    batteries: island.batteries,
    hot: () => island.power({ kind: 'hot', part: { ...PARTS[0], celsius: 88 } }),
    temperatures: island.gauges,
    offline: () => (offline = !offline),
    weather: () => island.forecast('Lyon'),
    ...Object.fromEntries(Object.entries(SETS).map(([name, set]) => [name, () => (island.battery = set)])),
    mains: () => island.battery && (island.battery = { ...island.battery, plugged: !island.battery.plugged, full: 50 }),
    saver: () => island.battery && (island.battery = { ...island.battery, saver: !island.battery.saver }),
    drain: () =>
      island.battery &&
      (island.battery = { ...island.battery, ...(island.battery.percent === 18 ? pc : { percent: 18, minutes: 50 }) }),
    // Without the app, Windows knows no `claude:` link either: questions open the website.
    claude: () => {
      island.claudeApp = !island.claudeApp
      island.apps = APPS.filter((app) => island.claudeApp || app.name !== 'Claude')
    },
  }
  // In the app, the bar lists Start's own apps.
  if (!isTauri()) {
    island.apps = APPS
    island.claudeApp = true
    island.battery = SETS.three
    island.thermal = PARTS
    island.load = LOAD
    island.shortcut = (new URLSearchParams(location.search).get('shortcut') ?? 'Win+Alt+S') || undefined
    island.lookup = recorded
    island.kept = COPIED
    island.holding = COPIED[0]
    island.paths = PATHS
  }
  addEventListener('keydown', (event) => {
    if (event.ctrlKey && event.altKey && event.code === 'Space') {
      event.preventDefault()
      return actions.bar()
    }
    if (event.altKey && ARROWS[event.key]) {
      event.preventDefault()
      return actions[ARROWS[event.key]]()
    }
    // Letters typed in the bar are text, not demo keys.
    if (event.target instanceof HTMLInputElement || event.ctrlKey || event.altKey || event.metaKey) return
    actions[KEYS[event.key]]?.()
  })
  // In dev, `?show=music&show=video` starts in those states. A page that frames the island drives it by name, and
  // hears when it can.
  const type = (line: string) => {
    const input = field()
    if (!input) return
    input.value = line
    input.dispatchEvent(new Event('input', { bubbles: true }))
  }
  const run = (data: unknown) => {
    const asked = message(data, Object.keys(actions))
    if (asked && 'type' in asked) type(asked.type)
    else if (asked) actions[asked.action]()
  }
  if (import.meta.env.DEV) new URLSearchParams(location.search).getAll('show').forEach(run)
  addEventListener('message', ({ origin, data }) => origin === location.origin && run(data))
  if (parent !== window) parent.postMessage('sumi:ready', location.origin)
  Object.assign(window, {
    __sumiDemo: { transitions: Object.keys(actions), trigger: (name: string) => actions[name]() },
  })
}
