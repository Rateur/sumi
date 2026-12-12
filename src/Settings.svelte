<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { listen as hear } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { tick } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { MediaQuery } from 'svelte/reactivity'
  import { fade } from 'svelte/transition'
  import logo from './assets/logo.svg'
  import { FORMATS } from './lib/clipboard'
  import { Ink, clip, corner, paces, type Box } from './lib/ink'
  import { percent } from './lib/power'
  import { CHOSEN, DEFAULTS, LOWS, SHORTCUTS, langFor, type Settings, type View, type Which } from './lib/settings'
  import { HOTS, degrees } from './lib/thermal'
  import { GLYPHS, WORDS, recorded, screenCard, screenMap, screenName, type Page } from './lib/settings.window'
  import { keysOf } from './lib/welcome'

  // The settings window: a rail of pages and their cards. Each change goes to Rust at once (settings.rs), which keeps
  // it, applies it and sends back what the window shows. The browser has no Rust: a stand-in keeps the choices, so
  // the window can be tried with `npm run dev` at /settings.html. In the app, nothing shows before Rust's answer.
  const tauri = isTauri()
  const FIRST_FREE = ['Win+Alt+S', 'Win+Alt+V', 'Win+Alt+C']
  let view = $state<View>({
    settings: DEFAULTS,
    keys: FIRST_FREE,
    startup: true,
    clipboard: [true, true],
    weather: true,
    version: 'dev',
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
  const PAGES: Page[] = ['general', 'activities', 'command', 'clipboard', 'weather']
  let page = $state<Page>('general')
  const reduced = $derived(prefersReducedMotion.current)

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
  }
  const card = $derived(screenCard(view.screens, view.settings.screen, view.chosen))
  let mapWidth = $state(0)
  let mapHeight = $state(0)
  const mapped = $derived(screenMap(view.screens, mapWidth, mapHeight))

  // The island's screen is filled with ink. Another screen and the ink gathers into a drop at the island, flies there
  // in an arc, stretched along its way, and spreads down from the island through the screen.
  let mapInk = $state<HTMLElement>()
  let mapDrop: Ink | undefined
  let flight: { phase: 'gather' | 'fly' | 'spread'; drop: Box; land: Box; to: Box } | undefined
  let inkedScreen = ''
  // The ink's layer reaches this far above the map, so the drop's arc isn't cut off.
  const SKY = 20
  const lifted = ([l, t, r, b]: Box): Box => [l, t + SKY, r, b + SKY]
  const screenBox = (s: { x: number; y: number; w: number; h: number }): Box => [s.x, s.y, s.x + s.w, s.y + s.h]
  const dropAt = (s: { x: number; y: number; w: number; pill: number }): Box => {
    const x = s.x + s.w * s.pill
    return [x - 7, s.y + 1, x + 7, s.y + 15]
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
    } else if (flight.phase === 'spread' && mapDrop.near(flight.to, 0.5)) flight = undefined
  }
  $effect(() => {
    const id = card.checked
    const s = mapped.find((m) => m.id === id)
    if (!mapInk) return
    if (!s) {
      // No screen of the island's is plugged in: no ink.
      flight = undefined
      mapDrop?.jump([0, 0, 0, 0])
      mapInk.style.clipPath = clip([0, 0, 0, 0], 0)
      inkedScreen = id
      return
    }
    const to = screenBox(s)
    mapDrop ??= new Ink(to, (box, now) => {
      if (mapInk) mapInk.style.clipPath = clip(lifted(box), corner(box[2] - box[0], box[3] - box[1]))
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
    } else if (flight) {
      // Picked again mid-flight: the drop turns there from where it is.
      flight = { phase: 'fly', drop: dropAt(from), land: dropAt(s), to }
      mapDrop.to(flight.land, now, paces(mapDrop.box, flight.land, 0.38, 0.42), 0.06)
    } else {
      flight = { phase: 'gather', drop: dropAt(from), land: dropAt(s), to }
      mapDrop.to(flight.drop, now, paces(mapDrop.box, flight.drop, 0.18, 0.24), 0)
    }
    inkedScreen = id
  })
  // A click on the main screen goes back to following it, as before any choice.
  const pickScreen = (id: string) => {
    const screen = view.screens.find((s) => s.id === id)?.main ? null : id
    if (screen !== view.settings.screen) set({ screen })
  }

  // Mica shows through only on Windows 11, which WebView2 reports as platform version 13 and up. Elsewhere, and
  // until it is known, the window paints its own paper.
  type Hints = { userAgentData?: { getHighEntropyValues(hints: string[]): Promise<{ platformVersion?: string }> } }
  let mica = $state(false)
  if (tauri)
    (navigator as Navigator & Hints).userAgentData
      ?.getHighEntropyValues(['platformVersion'])
      .then(({ platformVersion }) => (mica = parseInt(platformVersion ?? '0') >= 13))
      .catch(() => {})

  // The page shown is a drop of ink. Another page and it gathers, falls to that row stretched like a drop, and spreads
  // through it. Only the ink layer's clip changes each frame, and only while it moves. About follows the rail's foot.
  // When large text leaves the cards too little room, the rail folds to its glyphs, their names in tooltips.
  let rail = $state<HTMLElement>()
  let railInk = $state<HTMLElement>()
  let railHeight = $state(0)
  let inkHeight = $state(0)
  const folded = new MediaQuery('max-width: 35em')
  const rowBox = (el: HTMLElement): Box => [el.offsetLeft, el.offsetTop, el.offsetLeft + el.offsetWidth, el.offsetTop + el.offsetHeight]
  let navInk: Ink | undefined
  let falling: Box | undefined
  let inkedPage: Page | undefined
  $effect(() => {
    void [railHeight, folded.current]
    const row = rail?.querySelector<HTMLElement>(`button[data-page="${page}"]`)
    if (!rail || !row || !railInk) return
    inkHeight = rail.scrollHeight
    const to = rowBox(row)
    navInk ??= new Ink(to, (box, now) => {
      if (railInk) railInk.style.clipPath = clip(box, Math.min(box[2] - box[0], box[3] - box[1]) / 2)
      // Landed: the drop spreads through the row.
      if (falling && Math.abs(box[1] - falling[1]) < 2 && Math.abs(box[3] - falling[3]) < 2) {
        navInk?.to(falling, now, [0.4, 0.4, 0.4, 0.4], 0.04)
        falling = undefined
      }
    })
    if (page === inkedPage || !inkedPage || reduced) {
      falling = undefined
      navInk.jump(to)
    } else {
      const drop: Box = [to[0], to[1], Math.min(to[2], to[0] + 36), to[3]]
      const seconds = paces(navInk.box, drop, 0.26, 0.42)
      seconds[2] = 0.16
      navInk.to(drop, performance.now(), seconds, 0.1)
      falling = to
    }
    inkedPage = page
  })

  let heading = $state<HTMLElement>()
  // A button that goes once used leaves the focus on the page's title, never on nothing.
  const thenTitle = (act: Act) => call('settings_act', { act }).then(() => tick()).then(() => heading?.focus())

  // --- Shortcuts ---

  // The one being recorded, and what went wrong with the last try. Sumi lets go of its shortcuts meanwhile, so
  // pressing one of them reaches the window.
  let recording = $state<Which>()
  let problem = $state<{ which: Which; what: 'taken' | 'invalid' }>()

  function listen(which: Which) {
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

  // --- Reset, with Undo for 6 s ---

  let undo = $state<{ settings: Settings; startup: boolean }>()
  let undoTimer: ReturnType<typeof setTimeout> | undefined
  let resetButton = $state<HTMLButtonElement>()

  async function reset() {
    const before = { settings: view.settings, startup: view.startup }
    await set(DEFAULTS)
    if (!view.startup) await call('settings_startup', { on: true })
    undo = before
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

  // A choice's ink spreads from where it's pressed; from its middle with the keyboard.
  function inkFrom(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement
    const r = el.getBoundingClientRect()
    el.style.setProperty('--x', `${e.clientX - r.left}px`)
    el.style.setProperty('--y', `${e.clientY - r.top}px`)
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
</script>

{#snippet toggle(on: boolean, labelledby: string, flip: () => void)}
  <button class="toggle" class:on type="button" role="switch" aria-checked={on} aria-labelledby={labelledby} onclick={flip}>
    <span class="knob"></span>
  </button>
{/snippet}

{#snippet choice(
  labelledby: string,
  options: readonly { id: string; text: string; lang?: string }[],
  value: string,
  pick: (id: string) => void,
)}
  <div
    class="segmented"
    role="radiogroup"
    tabindex="-1"
    aria-labelledby={labelledby}
    onkeydown={(e) => arrows(e, options.map((o) => o.id), value, pick)}
  >
    {#each options as option, i (option.id)}
      <button
        type="button"
        role="radio"
        data-id={option.id}
        lang={option.lang}
        aria-checked={option.id === value}
        tabindex={option.id === value || (i === 0 && !options.some((o) => o.id === value)) ? 0 : -1}
        onpointerdown={inkFrom}
        onclick={() => pick(option.id)}>{option.text}</button
      >
    {/each}
  </div>
{/snippet}

{#snippet glyph(id: Page)}
  {@const [d, units] = GLYPHS[id]}
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 {units} {units}"><path {d} /></svg>
{/snippet}

<div class="window" class:mica class:still={reduced} {lang}>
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

    <div class="body">
      <nav aria-label={words.title} class:folded={folded.current} bind:this={rail} bind:clientHeight={railHeight}>
        {#each [...PAGES, 'about' as const] as id (id)}
          <button
            type="button"
            class:about={id === 'about'}
            data-page={id}
            aria-current={page === id ? 'page' : undefined}
            title={folded.current ? words.pages[id] : undefined}
            onclick={() => (page = id)}
          >
            {@render glyph(id)}
            <span>{words.pages[id]}</span>
          </button>
        {/each}
        <!-- The ink, over the rows: the same rows in paper on ink, cut to the drop's shape. -->
        <span class="rail-ink" aria-hidden="true" bind:this={railInk} style:height="{inkHeight}px">
          {#each [...PAGES, 'about' as const] as id (id)}
            <span class="row" class:about={id === 'about'}>{@render glyph(id)}<span>{words.pages[id]}</span></span>
          {/each}
        </span>
      </nav>

      <main>
        {#key page}
          <section in:fade={{ duration: reduced ? 0 : 120 }} aria-labelledby="title">
            <h1 id="title" tabindex="-1" bind:this={heading}>{words.pages[page]}</h1>

            {#if page === 'general'}
              <div class="card">
                <span id="startup" class="title">{words.startup}</span>
                {@render toggle(view.startup, 'startup', () => call('settings_startup', { on: !view.startup }))}
              </div>
              <div class="card">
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
              <div class="card">
                <span class="text">
                  <span id="screen" class="title">{words.screen}</span>
                  <span class="caption">{words.lines[card.line]}</span>
                </span>
                {#if view.screens.length}
                  <!-- The screens as Windows arranges them, for the mouse: the radios below stay what the keyboard and
                       screen readers use. -->
                  <div
                    class="map"
                    aria-hidden="true"
                    bind:clientWidth={mapWidth}
                    bind:clientHeight={mapHeight}
                    onclick={(e) => {
                      const id = (e.target as HTMLElement).closest<HTMLElement>('[data-screen]')?.dataset.screen
                      if (id) pickScreen(id)
                    }}
                  >
                    {#each mapped as s (s.id)}
                      <div
                        class="screen"
                        class:on={s.id === card.checked}
                        data-screen={s.id}
                        style:left="{s.x}px"
                        style:top="{s.y}px"
                        style:width="{s.w}px"
                        style:height="{s.h}px"
                      >
                        {#if s.band}<span class="band {s.band}"></span>{/if}
                        {#if s.id === card.island && s.id !== card.checked}<span class="pill" style:left="{s.pill * 100}%"></span>{/if}
                        {#if s.main}<span class="main">{words.mapMain}</span>{/if}
                      </div>
                    {/each}
                    <!-- The ink, over the screens: the same screens in paper on ink, cut to the drop's shape. -->
                    <div class="map-ink" bind:this={mapInk} style:--sky="{SKY}px">
                      {#each mapped as s (s.id)}
                        <div class="screen" style:left="{s.x}px" style:top="{s.y}px" style:width="{s.w}px" style:height="{s.h}px">
                          {#if s.band}<span class="band {s.band}"></span>{/if}
                          {#if s.id === card.checked}<span class="pill" style:left="{s.pill * 100}%"></span>{/if}
                          {#if s.main}<span class="main">{words.mapMain}</span>{/if}
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}
                {#if card.offers}
                  {@render choice(
                    'screen',
                    view.screens.map((s) => ({ id: s.id, text: screenName(s, view.screens, lang) })),
                    card.checked,
                    pickScreen,
                  )}
                {/if}
              </div>
              <div class="card">
                <span class="text">
                  <span id="unshared" class="title">{words.unshared}</span>
                  <span class="caption">{words.unsharedFor}</span>
                </span>
                {@render toggle(view.settings.unshared, 'unshared', () => set({ unshared: !view.settings.unshared }))}
              </div>
            {:else if page === 'activities'}
              <h2>{words.atRestTitle}</h2>
              <p class="intro">{words.atRest}</p>
              {#each CHOSEN as kind (kind)}
                <div class="card">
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
              <p class="note">{words.always}</p>
              <h2>{words.timer}</h2>
              <div class="card">
                <span class="text">
                  <span id="chime" class="title">{words.chime}</span>
                  <span class="caption">{words.chimeFor}</span>
                </span>
                {@render toggle(view.settings.chime, 'chime', () => set({ chime: !view.settings.chime }))}
              </div>
              <h2>{words.battery}</h2>
              <div class="card">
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
              <h2>{words.temperatures}</h2>
              <div class="card">
                <span class="text">
                  <span id="heat" class="title">{words.heat}</span>
                  <span class="caption">{words.heatFor}</span>
                </span>
                {@render toggle(view.settings.heat, 'heat', () => set({ heat: !view.settings.heat }))}
              </div>
              {#if view.settings.heat}
                <div class="card">
                  <span class="text">
                    <span id="hot" class="title">{words.hot}</span>
                    <span class="caption">{words.hotFor}</span>
                  </span>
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
              {/if}
            {:else if page === 'command'}
              <h2>{words.shortcuts}</h2>
              {#each SHORTCUTS as which, i (which)}
                {@const keys = keysOf(view.keys[i] ?? undefined, lang)}
                <div class="card">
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
                    class:listening={recording === which}
                    aria-label={recording === which
                      ? words.press
                      : `${words.which[which]}${words.colon}${keys?.join(' + ') ?? words.none}`}
                    onclick={() => listen(which)}
                    onkeydown={record}
                    onblur={stop}
                  >
                    {#if recording === which}
                      <span class="press"><span class="dot"></span>{words.press}</span>
                    {:else if keys}
                      {#each keys as key, k (k)}<kbd>{key}</kbd>{/each}
                    {:else}
                      <span class="none">{words.none}</span>
                    {/if}
                  </button>
                </div>
              {/each}
            {:else if page === 'clipboard'}
              {@const [on, kept] = view.clipboard}
              <div class="card">
                <span class="text">
                  <span class="title">{words.history}</span>
                  <span class="caption">{on ? words.on : words.off}</span>
                </span>
                {#if on}
                  <button type="button" class="button" onclick={() => thenTitle('pause')}>{words.pause}</button>
                {/if}
              </div>
              {#if kept}
                <div class="card">
                  <span class="text">
                    <span class="title">{words.clearAll}</span>
                    <span class="caption">{words.cleared}</span>
                  </span>
                  <button type="button" class="button" onclick={() => thenTitle('clear')}>{words.clear}</button>
                </div>
              {/if}
              <div class="card">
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
            {:else if page === 'weather'}
              <div class="card">
                <span class="text">
                  <span class="title">{words.city}</span>
                  <span class="caption">{view.weather ? words.kept : words.nothing}</span>
                </span>
                {#if view.weather}
                  <button type="button" class="button" onclick={() => thenTitle('forget')}>{words.forget}</button>
                {/if}
              </div>
            {:else}
              <div class="card">
                <img class="logo" src={logo} alt="" width="40" height="40" />
                <span class="text">
                  <span class="title strong">Sumi {view.version}</span>
                  <span class="caption">{words.licence}</span>
                </span>
              </div>
              <div class="card links">
                {#each LINKS as act (act)}
                  <button type="button" class="link" onclick={() => call('settings_act', { act })}>
                    {words[act]}
                    <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12"><path d="M4 2h6v6M10 2L3 9" /></svg>
                  </button>
                {/each}
              </div>
              <div class="card">
                <span class="title">{words.reset}</span>
                <button type="button" class="button" bind:this={resetButton} onclick={reset}>{words.resetButton}</button>
              </div>
            {/if}
          </section>
        {/key}
      </main>
    </div>

    <div class="status" role="status">
      {#if undo}
        <div class="toast" in:fade={{ duration: reduced ? 0 : 120 }}>
          <span>{words.done}</span>
          <button type="button" onclick={back}>{words.undo}</button>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  /* Ink on paper: the island is the only heavy black object, so the window is paper, hairlines and text. */
  .window {
    --base: #f3f1ec;
    --card: rgb(251 250 247 / 0.72);
    --hair: rgb(0 0 0 / 0.08);
    --text: #111;
    --text2: #5e5b55;
    --stroke: #6b6862;
    --on: #111;
    --on-text: #f3f1ec;
    --hover: rgb(0 0 0 / 0.04);
    --ghost: rgb(0 0 0 / 0.24);
    --key: rgb(0 0 0 / 0.03);
    --ring: transparent;
    --spring: linear(0, 0.06 2%, 0.23 5%, 0.5 9.6%, 0.77 15%, 0.93 21%, 1.02 28%, 1.04 34%, 1.03 42%, 1.005 55%, 0.998 70%, 1);
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    background: var(--base);
    color: var(--text);
    font: 14px/20px 'Segoe UI Variable Text', 'Segoe UI', Inter, system-ui, sans-serif;
    font-variant-numeric: tabular-nums;
    -webkit-font-smoothing: antialiased;
  }

  @media (prefers-color-scheme: dark) {
    .window {
      --base: #151515;
      --card: rgb(255 255 255 / 0.05);
      --hair: rgb(255 255 255 / 0.08);
      --text: #f2f0eb;
      --text2: #a9a59d;
      --stroke: #8f8b84;
      --on: #f2f0eb;
      --on-text: #151515;
      --hover: rgb(255 255 255 / 0.06);
      --ghost: rgb(255 255 255 / 0.3);
      --key: rgb(255 255 255 / 0.04);
      --ring: rgb(255 255 255 / 0.12);
    }
  }

  /* The window, the page and the rail are bare Mica; cards sit on a translucent layer. */
  .window.mica {
    background: transparent;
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

  button:focus-visible,
  h1:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }

  h1:focus:not(:focus-visible) {
    outline: none;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  svg path {
    vector-effect: non-scaling-stroke;
  }

  header {
    flex: none;
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    height: 50px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding-left: 16px;
    font-size: 12px;
    color: var(--text2);
    pointer-events: none;
  }

  .controls {
    display: flex;
  }

  .controls button {
    display: grid;
    place-items: center;
    width: 46px;
    height: 32px;
  }

  .controls button:hover {
    background: var(--hover);
  }

  .controls .close:hover {
    background: #c42b1c;
    color: #fff;
  }

  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }

  nav {
    position: relative;
    flex: none;
    width: 220px;
    box-sizing: border-box;
    padding: 4px 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
  }

  nav.folded {
    width: auto;
  }

  /* Folded, the names stay for screen readers. */
  nav.folded button span,
  nav.folded .row > span {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  nav button,
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 36px;
    box-sizing: border-box;
    padding: 0 12px;
    border-radius: 4px;
  }

  nav button:hover {
    background: var(--hover);
  }

  nav .about {
    margin-top: auto;
  }

  /* The ink layers: paper on ink over the whole rail or map, cut to the drop's shape by its clip, which only changes
     while the drop moves. Nothing else about them changes. */
  .rail-ink,
  .map-ink {
    position: absolute;
    left: 0;
    top: 0;
    width: 100%;
    background: var(--on);
    color: var(--on-text);
    pointer-events: none;
    clip-path: xywh(0 0 0 0);
  }

  /* The same rows as the rail's, so its copy of the page names sits exactly on them. */
  .rail-ink {
    box-sizing: border-box;
    padding: 4px 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    box-sizing: border-box;
    padding: 4px 32px 32px 12px;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  h1 {
    margin: 0 0 20px;
    font: 600 28px/36px 'Segoe UI Variable Display', 'Segoe UI', Inter, system-ui, sans-serif;
  }

  /* Groups sit 24 px apart, each under its header. */
  h2 {
    margin: 24px 0 4px;
    font-size: 14px;
    font-weight: 600;
  }

  h1 + h2 {
    margin-top: 0;
  }

  .intro,
  .note {
    margin: 0 0 8px;
    font-size: 13px;
    color: var(--text2);
  }

  .note {
    margin: 8px 0 0;
  }

  .card {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-height: 64px;
    box-sizing: border-box;
    padding: 12px 16px;
    border-radius: 4px;
    background: var(--card);
    border: 1px solid var(--hair);
  }

  /* The control wraps under its words only when they get too narrow, as with large text. */
  .card > .title,
  .card > .text {
    flex: 1 1 12em;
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
    color: var(--text2);
  }

  .problem {
    color: var(--text);
    font-weight: 600;
  }

  /* A 40 × 20 switch: an outline off, ink on, its knob springing across. */
  .toggle {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    flex: none;
    width: 40px;
    height: 20px;
    box-sizing: border-box;
    border-radius: 10px;
    border: 1px solid var(--stroke);
    transition:
      background-color 0.15s ease-out,
      border-color 0.15s ease-out;
  }

  .knob {
    position: absolute;
    left: 3px;
    top: 3px;
    width: 12px;
    height: 12px;
    border-radius: 6px;
    background: var(--stroke);
    transition:
      transform 0.3s var(--spring),
      background-color 0.15s ease-out;
  }

  /* On, ink floods the track from the knob; off, it drains back into it. */
  .toggle::before {
    content: '';
    position: absolute;
    z-index: -1;
    left: 8px;
    top: 50%;
    width: 72px;
    height: 72px;
    margin: -36px 0 0 -36px;
    border-radius: 50%;
    background: var(--on);
    transform: scale(0);
    transition: transform 0.2s ease-in;
  }

  .toggle.on::before {
    transform: scale(1);
    transition: transform 0.36s cubic-bezier(0.1, 0.6, 0.3, 1);
  }

  .toggle.on {
    border-color: var(--on);
  }

  .toggle.on .knob {
    background: var(--on-text);
    transform: translateX(20px);
  }

  .segmented {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 2px;
    border-radius: 6px;
    border: 1px solid var(--hair);
  }

  .segmented button {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    min-height: 28px;
    padding: 0 12px;
    border-radius: 4px;
    font-size: 13px;
    transition:
      background-color 0.15s ease-out,
      color 0.15s ease-out;
  }

  /* The chosen one fills with ink from where it was pressed, the way a drop wicks into paper; the one left dries. */
  .segmented button::before {
    content: '';
    position: absolute;
    z-index: -1;
    left: var(--x, 50%);
    top: var(--y, 50%);
    width: 240px;
    height: 240px;
    margin: -120px 0 0 -120px;
    border-radius: 50%;
    background: var(--on);
    transform: scale(0);
    transition: transform 0.2s ease-in;
  }

  .segmented button[aria-checked='true']::before {
    transform: scale(1);
    transition: transform 0.42s cubic-bezier(0.1, 0.6, 0.3, 1);
  }

  .segmented button:hover {
    background: var(--hover);
  }

  .segmented button[aria-checked='true'] {
    color: var(--on-text);
    transition: color 0.12s ease-out 0.05s;
  }

  /* The screen map, 120 px tall across the card: paper screens in a grey line, the island's in ink, as its radio. */
  .map {
    position: relative;
    flex: 1 0 100%;
    height: 120px;
  }

  .screen {
    position: absolute;
    box-sizing: border-box;
    display: grid;
    place-items: center;
    container-type: size;
    border-radius: 4px;
    border: 1px solid var(--stroke);
    background: var(--card);
    color: var(--text2);
    transition:
      background-color 0.15s ease-out,
      border-color 0.15s ease-out,
      color 0.15s ease-out;
  }

  .screen:not(.on) {
    cursor: pointer;
  }

  .screen:not(.on):hover {
    border-color: var(--text);
  }

  .map-ink {
    top: calc(-1 * var(--sky));
    height: calc(100% + var(--sky));
  }

  .map-ink > .screen {
    margin-top: var(--sky);
  }

  .map-ink .screen {
    border-color: transparent;
    background: none;
    color: var(--on-text);
    transition: none;
  }

  .map-ink .pill {
    background: var(--on-text);
  }

  /* The taskbar, on the edge Windows gives it. */
  .band {
    position: absolute;
    background: currentColor;
    opacity: 0.5;
  }

  .band.bottom,
  .band.top {
    left: 0;
    right: 0;
    height: 3px;
  }

  .band.left,
  .band.right {
    top: 0;
    bottom: 0;
    width: 3px;
  }

  .band.bottom {
    bottom: 0;
  }

  .band.top {
    top: 0;
  }

  .band.left {
    left: 0;
  }

  .band.right {
    right: 0;
  }

  /* The island, at the top centre of the work area. */
  .pill {
    position: absolute;
    top: 3px;
    width: 12px;
    height: 3px;
    border-radius: 1.5px;
    transform: translateX(-50%);
    background: var(--on);
  }

  .band.top + .pill {
    top: 6px;
  }

  .main {
    font-size: 12px;
    line-height: 16px;
  }

  @container (width < 64px) or (height < 40px) {
    .main {
      display: none;
    }
  }

  .button {
    min-height: 32px;
    padding: 0 14px;
    box-sizing: border-box;
    border-radius: 4px;
    border: 1px solid var(--ghost);
    font-size: 13px;
  }

  .button:hover,
  .recorder:hover,
  .link:hover {
    background: var(--hover);
  }

  .recorder {
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 32px;
    padding: 0 4px;
    border-radius: 6px;
  }

  kbd {
    display: inline-flex;
    align-items: center;
    height: 24px;
    box-sizing: border-box;
    padding: 0 8px;
    border-radius: 4px;
    border: 1px solid var(--ghost);
    border-bottom-width: 2px;
    background: var(--key);
    font-family: inherit;
    font-size: 12px;
    font-weight: 500;
  }

  .press {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 24px;
    box-sizing: border-box;
    padding: 0 10px;
    border-radius: 4px;
    border: 1px dashed var(--stroke);
    font-size: 12px;
    color: var(--text2);
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: var(--text);
  }

  .none {
    padding: 0 6px;
    font-size: 13px;
    color: var(--text2);
  }

  /* A hairline, so the black tile shows on dark. */
  .brand img,
  .logo {
    flex: none;
    border-radius: 3.5px;
    box-shadow: 0 0 0 1px var(--ring);
  }

  .logo {
    border-radius: 9px;
  }

  .links {
    flex-direction: column;
    align-items: stretch;
    gap: 0;
    padding: 4px;
  }

  .link {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding: 0 12px;
    border-radius: 4px;
  }

  /* Bottom centre, over everything, with one action. */
  .status {
    position: fixed;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
  }

  .toast {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 36px;
    box-sizing: border-box;
    padding: 0 8px 0 14px;
    border-radius: 6px;
    background: var(--text);
    color: var(--base);
    font-size: 13px;
  }

  .toast button {
    min-height: 28px;
    padding: 0 8px;
    border-radius: 4px;
    font-weight: 600;
    text-decoration: underline;
  }

  .toast button:focus-visible {
    outline-color: var(--base);
  }

  /* With reduced motion, changes are instant. */
  .still *,
  .still *::before {
    transition: none !important;
  }

  @media (forced-colors: active) {
    .window {
      background: Canvas;
    }

    .card,
    .segmented,
    .toggle,
    .button,
    kbd {
      border: 1px solid CanvasText;
    }

    .toggle::before,
    .segmented button::before {
      display: none;
    }

    .rail-ink,
    .map-ink {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }

    .toggle.on,
    .segmented button[aria-checked='true'],
    nav button[aria-current='page'] {
      background: Highlight;
      color: HighlightText;
      forced-color-adjust: none;
    }

    .knob,
    .toggle.on .knob {
      background: ButtonText;
      forced-color-adjust: none;
    }

    .toggle.on .knob {
      background: HighlightText;
    }

    .map {
      forced-color-adjust: none;
    }

    .screen {
      background: Canvas;
      border-color: CanvasText;
      color: CanvasText;
    }

    .screen.on,
    .screen:not(.on):hover {
      border-color: Highlight;
    }

    .screen.on {
      background: Highlight;
      color: HighlightText;
    }

    .pill {
      background: CanvasText;
    }

    .map-ink .pill {
      background: HighlightText;
    }
  }
</style>
