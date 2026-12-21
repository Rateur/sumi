<script lang="ts">
  import { untrack } from 'svelte'
  import type { TransitionConfig } from 'svelte/transition'
  import { keyOf, located, type Choice, type Lang } from '../lib/intent'
  import { Spring } from '../lib/spring'
  import Mark, { type Listed } from './Mark.svelte'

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
    onhelp,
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
    /** `locate` for Ctrl+Enter: an app's or a path's file, shown in its folder. */
    onrun: (choice: Choice<Listed>, locate: boolean) => void
    /** `?` on its own: the bar lists what it does. */
    onhelp?: () => void
    onclose: () => void
  } = $props()

  // Tab and Shift+Tab turn through the alternatives; typing starts over from the top guess.
  let pick = $state(0)
  const choice = $derived(choices.length ? choices[pick % choices.length] : undefined)
  // A chip that waited for Rust, a path or a file search, starts over from its answer: a Tab pressed meanwhile turned
  // through the wait's own alternatives, not the answer's.
  let waiting = false
  $effect(() => {
    const now = choices[0]?.kind === 'none' && choices[0].label === '…'
    untrack(() => {
      if (waiting && !now) pick = 0
      waiting = now
    })
  })
  // While Ctrl is held, the chip says what Ctrl+Enter does, where it does something else than Enter.
  let ctrl = $state(false)
  const where = $derived(choice && ctrl ? located(choice, lang) : undefined)
  const face = $derived(choice && where ? { ...choice, label: where } : choice)
  // While the chip shrinks away on an empty line, it keeps its last label.
  let shown = $state<Choice<Listed>>()
  $effect(() => {
    if (face) shown = face
  })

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
    const next = face?.label ?? ''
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
  function run(press: boolean, locate = false) {
    if (!choice || running) return
    running = true
    const picked = choice
    if (press) give()
    // The bar may stay open, as for the weather's consent: the next Enter counts.
    setTimeout(() => {
      onrun(picked, locate && !!located(picked, lang))
      running = false
    }, reduced ? 0 : 110)
  }

  function keydown(event: KeyboardEvent) {
    // AltGr reaches the page as Ctrl and Alt: typing `\` or `@` holds no Ctrl.
    if (event.key === 'Control') ctrl = event.ctrlKey && !event.altKey
    const key = keyOf(event)
    if (!key) return
    event.preventDefault()
    if (key === 'run' || key === 'locate') run(true, key === 'locate')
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
  // A line put in the bar from its list keeps the caret at its end.
  const focus = (node: HTMLInputElement) => {
    if (window !== parent) return
    node.focus()
    node.setSelectionRange(node.value.length, node.value.length)
  }
</script>

{#snippet chipFace(choice: Choice<Listed>)}
  <Mark {choice} />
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
  oninput={() => {
    pick = 0
    if (line.trim() === '?') onhelp?.()
  }}
  onkeydown={keydown}
  onkeyup={(event) => (ctrl = event.ctrlKey && !event.altKey)}
  onblur={() => (ctrl = false)}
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
  onclick={(event) => event.detail < 2 && run(false, event.ctrlKey && !event.altKey)}
>
  {#if shown}
    <!-- The ellipsis waits for the chip to settle, so a growing label is revealed, not cut. -->
    <span class="row" class:moving={drawn.moving}>{@render chipFace(shown)}</span>
    <!-- Laid out at its own width, out of sight: the chip springs to it. -->
    <span class="row ghost" aria-hidden="true" bind:offsetWidth={natural}>
      {@render chipFace(face ?? shown)}
    </span>
  {/if}
</button>
<!-- What a screen reader hears as the chip changes: what Enter does. Ctrl, which stops a screen reader's speech, never
     makes it speak. -->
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

  /* The chip is outlined in a contrast theme; the mark keeps its colors (Mark.svelte). */
  @media (forced-colors: active) {
    .chip {
      outline: 1px solid CanvasText;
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
