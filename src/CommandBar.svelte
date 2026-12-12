<script lang="ts" module>
  import { CAPTURE_GLYPHS } from './lib/capture'
  import { GLYPHS } from './lib/clipboard'
  import { ASSISTANTS, keyOf, type App, type Choice, type Lang, type Target } from './lib/intent'
  import { SLIDERS } from './lib/settings'
  import { THERMOMETER } from './lib/thermal'
  import { METER } from './lib/usage'
  import { DRAWINGS, type Glyph } from './lib/weather'

  /** An app from the list, with the color of the monogram that stands in until its icon loads. Start's apps have
   * the id Rust opens them by, and their icon once it is read. */
  export type Listed = App & { color: string; id?: string; icon?: Icon | null }
  type Icon = { side: number; rgba: string }

  // Monograms for the assistants, until their icons ship.
  const MARKS: Record<Target, string> = {
    claude: '#D97757',
    chatgpt: '#10A37F',
    gemini: '#4285F4',
    perplexity: '#20808D',
    search: '#5F6368',
  }

  /**
   * What fills the 16 px icon slot: the app's icon, a monogram, a clock, a battery, a thermometer, a meter for the
   * usage, a cloud for the weather, the clipboard, the capture's loupe, the settings' sliders, an equals sign for a
   * sum, a letter for big type, or the timer's amber ring. `drawing` is a path on 16 units.
   */
  export function markOf(choice: Choice<Listed>): {
    letter?: string
    color?: string
    icon?: Icon
    glyph?: Glyph
    drawing?: string
  } {
    if (choice.kind === 'app' && choice.app.icon) return { icon: choice.app.icon }
    if (choice.kind === 'app') return { letter: choice.app.name[0], color: choice.app.color }
    if (choice.kind === 'ask') return { letter: ASSISTANTS[choice.to].name[0], color: MARKS[choice.to] }
    if (choice.kind === 'weather') return { glyph: 'cloud' }
    if (choice.kind === 'clipboard') return { drawing: GLYPHS.clip }
    if (choice.kind === 'capture') return { drawing: CAPTURE_GLYPHS.loupe }
    if (choice.kind === 'settings') return { drawing: SLIDERS }
    if (choice.kind === 'temperature') return { drawing: THERMOMETER }
    if (choice.kind === 'usage') return { drawing: METER }
    if (choice.kind === 'calc') return { drawing: 'M3.5 6h9M3.5 10h9' }
    if (choice.kind === 'large') return { drawing: 'M3 13.5 8 2.5l5 11M4.8 9.5h6.4' }
    return {}
  }
</script>

<script lang="ts">
  import { untrack } from 'svelte'
  import type { TransitionConfig } from 'svelte/transition'
  import { Spring } from './lib/spring'
  import { paintIcon } from './PrivacyCard.svelte'

  // The command bar's content: the field, and one chip that says what Enter, or a click on it, will do. The bar's
  // shape stays in Island.svelte, which lends its content transitions; the chip's own small springs run here, only
  // while they move.
  let {
    line = $bindable(),
    choices,
    lang,
    reduced,
    question,
    shortcut,
    enter,
    exit,
    onrun,
    onclose,
  }: {
    line: string
    choices: Choice<Listed>[]
    lang: Lang
    reduced: boolean
    /** A question the chip answers, in three parts, the middle one cut first: the weather's consent. */
    question?: [string, string, string]
    /** The shortcut that opens the bar, as Rust registered it: `Win+Alt+S`. */
    shortcut?: string
    enter: (node: HTMLElement, params?: { step?: number }) => TransitionConfig
    exit: (node: HTMLElement, params?: { shrinks?: boolean }) => TransitionConfig
    onrun: (choice: Choice<Listed>) => void
    onclose: () => void
  } = $props()

  // Tab and Shift+Tab turn through the alternatives; typing starts over from the top guess.
  let pick = $state(0)
  const choice = $derived(choices.length ? choices[pick % choices.length] : undefined)
  // While the chip shrinks away on an empty line, it keeps its last label.
  let shown = $state<Choice<Listed>>()
  $effect(() => {
    if (choice) shown = choice
  })
  const mark = $derived(shown && markOf(shown))

  // The chip's width, its sideways nudge on Tab, the label's 4 px slide and the press, in percent.
  const width = new Spring(0)
  const nudge = new Spring(0)
  const slide = new Spring(0)
  const scale = new Spring(100)
  const springs = [width, nudge, slide, scale]
  let drawn = $state({ width: 0, nudge: 0, slide: 0, scale: 100, moving: false })
  let raf = 0

  function wake() {
    raf ||= requestAnimationFrame(frame)
  }

  // The page's own clock, as every spring starts on: in a frame, Chromium's rAF time can run seconds behind it.
  function frame() {
    raf = 0
    const t = performance.now()
    springs.forEach((s) => s.update(t))
    drawn = { width: width.value, nudge: nudge.value, slide: slide.value, scale: scale.value, moving: !width.resting }
    if (springs.some((s) => !s.resting)) raf = requestAnimationFrame(frame)
  }
  $effect(() => () => cancelAnimationFrame(raf))

  // Only the width springs to a new label: no fade, and the height never changes.
  let natural = $state(0)
  $effect(() => {
    // offsetWidth rounds: one more pixel keeps a label with a fraction of a pixel from its ellipsis.
    const target = choice ? natural + 1 : 0
    untrack(() => {
      if (target === width.target) return
      if (reduced) width.jump(target)
      else {
        const grows = target > width.value
        // A shrink that may not bounce starts from a standstill, as the island's own do.
        if (!grows && width.velocity < 0) width.jump(width.value)
        width.to(target, grows ? 0.4 : 0.32, grows ? 0.15 : 0, performance.now())
      }
      wake()
    })
  })

  // A new label slides in by 4 px, from the side the alternatives turn to.
  let turn = 1
  let label = ''
  $effect(() => {
    const next = choice?.label ?? ''
    untrack(() => {
      if (label && next && next !== label && !reduced) {
        slide.jump(4 * turn)
        slide.to(0, 0.3, 0, performance.now())
        wake()
      }
      label = next
      turn = 1
    })
  })

  // The chip gives under Enter or a press.
  function give() {
    if (reduced) return
    const t = performance.now()
    scale.to(100, 0.3, 0.3, t)
    scale.kick(-80, t)
    wake()
  }

  // Enter, or a click on the chip: the bar folds into the answer 110 ms after the chip gives. A press already gave.
  let running = false
  function run(press: boolean) {
    if (!choice || running) return
    running = true
    const picked = choice
    if (press) give()
    // The bar may stay open, as for the weather's consent: the next Enter counts.
    setTimeout(() => {
      onrun(picked)
      running = false
    }, reduced ? 0 : 110)
  }

  function keydown(event: KeyboardEvent) {
    const key = keyOf(event)
    if (!key) return
    event.preventDefault()
    if (key === 'run') run(true)
    else if (key === 'close') onclose()
    else if (choices.length > 1) {
      turn = key === 'previous' ? -1 : 1
      pick = (pick + turn + choices.length) % choices.length
      if (reduced) return
      // The chip gives a little sideways, as a page turns.
      const t = performance.now()
      nudge.to(0, 0.36, 0.35, t)
      nudge.kick(-90 * turn, t)
      wake()
    }
  }

  // In a frame on the site, the bar mustn't take the page's focus: keys would type in it instead of scrolling.
  const focus = (node: HTMLInputElement) => {
    if (window === parent) node.focus()
  }
</script>

{#snippet face(choice: Choice<Listed>, mark: ReturnType<typeof markOf>)}
  <span class="mark" style:background={mark.color}>
    {#if mark.icon}
      <canvas use:paintIcon={mark.icon}></canvas>
    {:else if mark.letter}
      {mark.letter}
    {:else if choice.kind === 'clock'}
      <svg class="clock" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6" /><path d="M8 5v3.5l2 1.5" /></svg>
    {:else if choice.kind === 'battery'}
      <svg class="battery" viewBox="0 0 16 16"><rect x="1.5" y="4.5" width="11" height="7" rx="2" /><path d="M14.5 7v2" /></svg>
    {:else if mark.glyph}
      <svg class="sky" viewBox="0 0 24 24"><path d={DRAWINGS[mark.glyph]} /></svg>
    {:else if mark.drawing}
      <svg class="drawn" viewBox="0 0 16 16"><path d={mark.drawing} /></svg>
    {:else}
      <svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="6" /></svg>
    {/if}
  </span>
  <span class="label" style:translate="{drawn.slide}px 0">{choice.label}</span>
  <span class="enter">↵</span>
{/snippet}

<input
  class="field"
  class:asking={!!question}
  type="text"
  bind:value={line}
  readonly={!!question}
  placeholder={lang === 'fr' ? 'Minuteur, app, question…' : 'Timer, app, question…'}
  aria-label={lang === 'fr' ? 'Barre de commande' : 'Command bar'}
  aria-keyshortcuts={shortcut?.replace('Win', 'Meta')}
  spellcheck="false"
  autocomplete="off"
  use:focus
  oninput={() => (pick = 0)}
  onkeydown={keydown}
  in:enter|global
  out:exit|global
/>
{#if question}
  <!-- The field keeps the focus and the whole sentence, out of sight; this shows it with the city cut first. -->
  <span class="field question" aria-hidden="true" out:exit|global>
    <span>{question[0]}</span><span class="city">{question[1]}</span><span>{question[2]}</span>
  </span>
{/if}
<!-- A click does what Enter does; a double click's second one doesn't count, so it never says the weather's yes. The
     field keeps the focus, so the chip is never a Tab stop: Tab turns it. Its name is the whole label, even cut. -->
<button
  type="button"
  class="chip"
  tabindex="-1"
  aria-label={shown?.label}
  style:width="{drawn.width}px"
  style:translate="{drawn.nudge}px 0"
  style:scale={drawn.scale / 100}
  in:enter|global={{ step: 1 }}
  out:exit|global
  onpointerdown={(event) => event.button === 0 && choice && !running && give()}
  onclick={(event) => event.detail < 2 && run(false)}
>
  {#if shown && mark}
    <!-- The ellipsis waits for the chip to settle, so a growing label is revealed, not cut. -->
    <span class="row" class:moving={drawn.moving}>{@render face(shown, mark)}</span>
    <!-- Laid out at its own width, out of sight: the chip springs to it. -->
    <span class="row ghost" aria-hidden="true" bind:offsetWidth={natural}>
      {@render face(choice ?? shown, mark)}
    </span>
  {/if}
</button>
<!-- What a screen reader hears as the chip changes. -->
<span class="spoken" role="status">{choice?.label}</span>

<style>
  /* The field takes the room the chip leaves, up to 12 px before it, as a question does. */
  .field {
    flex: 1 1 auto;
    min-width: 0;
    margin: 0 12px 0 0;
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    color: #fff;
    font: inherit;
    font-size: 15px;
    font-weight: 500;
    caret-color: #fff;
  }

  .field::placeholder {
    color: rgb(255 255 255 / 0.6);
  }

  .field.asking {
    position: absolute;
    width: 0;
    opacity: 0;
  }

  /* A question takes the room the chip leaves. A long city gets an ellipsis, so the end always shows. */
  .question {
    display: flex;
    flex: 1 1 auto;
    margin-right: 12px;
    overflow: hidden;
    white-space: pre;
  }

  .question > span {
    flex: none;
  }

  .question > .city {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* The chip has no padding of its own, so it can spring down to nothing. It lights up under the cursor. */
  .chip {
    position: relative;
    flex: none;
    height: 28px;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.14);
    color: inherit;
    font: inherit;
    font-size: 13px;
    font-weight: 500;
    cursor: default;
    transition: background-color 0.2s;
  }

  .chip:hover {
    background: rgb(255 255 255 / 0.2);
  }

  .row {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    padding: 0 10px 0 6px;
  }

  /* One rule for every answer: 300 px at most, which leaves the field about 140 px of the bar's 480. */
  .ghost {
    position: absolute;
    top: 0;
    left: 0;
    width: max-content;
    max-width: 300px;
    visibility: hidden;
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    width: 16px;
    height: 16px;
    border-radius: 5px;
    color: #fff;
    font-size: 10px;
    font-weight: 700;
  }

  .mark canvas {
    width: 100%;
    height: 100%;
  }

  .mark svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: #fbbf24;
    stroke-width: 2;
  }

  .mark svg.clock,
  .mark svg.battery,
  .mark svg.sky,
  .mark svg.drawn {
    stroke: #fff;
    stroke-linecap: round;
  }

  .mark svg.drawn {
    stroke-width: 1.6;
    stroke-linejoin: round;
  }

  /* Drawn on 24 units, so its stroke matches the clock's at 14 px. */
  .mark svg.sky {
    stroke-width: 2.8;
    stroke-linejoin: round;
  }

  .label {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .moving .label {
    text-overflow: clip;
  }

  .enter {
    flex: none;
    color: rgb(255 255 255 / 0.6);
  }

  /* The slot and the glyph keep their colors in a contrast theme; the chip itself is outlined. */
  @media (forced-colors: active) {
    .chip {
      outline: 1px solid CanvasText;
    }

    .mark {
      forced-color-adjust: none;
    }
  }

  .spoken {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
