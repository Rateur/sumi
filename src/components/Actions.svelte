<script lang="ts">
  import { untrack } from 'svelte'
  import type { TransitionConfig } from 'svelte/transition'
  import { ACTION_WORDS, type ActionRow } from '../lib/actions'
  import type { Lang } from '../lib/intent'
  import { ENTER, EXIT, FILTER_IN, HL, bezier } from '../lib/motion'
  import { LIST } from '../lib/shapes'
  import { Spring } from '../lib/spring'
  import Mark, { type Listed } from './Mark.svelte'

  // What the bar does, listed under its own row by `?` or Win+Alt+A: the field and the count, then a row per action, its
  // mark, its name and the line that does it, with the ink highlight and the chip that rides it, as the clipboard
  // history's list has them. The shape stays in Island.svelte, which lends its content transitions and the height it
  // draws. These springs run here, only while they move.
  let {
    items,
    total,
    query = $bindable(),
    lang,
    reduced,
    height,
    enter,
    exit,
    onrun,
    onclose,
  }: {
    /** What the filter keeps, in the list's order. */
    items: readonly ActionRow<Listed>[]
    total: number
    query: string
    lang: Lang
    reduced: boolean
    height: number
    enter: (node: HTMLElement, params?: { step?: number }) => TransitionConfig
    exit: (node: HTMLElement, params?: { shrinks?: boolean }) => TransitionConfig
    onrun: (action: ActionRow<Listed>) => void
    onclose: () => void
  } = $props()

  const words = $derived(ACTION_WORDS[lang])
  const entering = bezier(...ENTER.easing)
  const leaving = bezier(...EXIT.easing)

  // The highlight's two edges, the scroll, the chip's width, its label's 4 px slide and its press, in percent, and
  // each row's place, keyed by its name, which is unique.
  const top = new Spring(0)
  const bottom = new Spring(LIST.row)
  const scroll = new Spring(0)
  const width = new Spring(0)
  const slide = new Spring(0)
  const press = new Spring(100)
  const places: Record<string, Spring> = Object.create(null)
  const springs = () => [top, bottom, scroll, width, slide, press, ...Object.values(places)]
  let drawn = $state.raw({ top: 0, bottom: LIST.row as number, scroll: 0, width: 0, slide: 0, press: 100, moving: false })
  let at = $state.raw(new Map<string, number>())
  let raf = 0

  function wake() {
    raf ||= requestAnimationFrame(frame)
  }

  function frame() {
    raf = 0
    const t = performance.now()
    const all = springs()
    all.forEach((s) => s.update(t))
    drawn = {
      top: top.value,
      bottom: bottom.value,
      scroll: scroll.value,
      width: width.value,
      slide: slide.value,
      press: press.value,
      moving: !width.resting,
    }
    at = new Map(Object.entries(places).map(([name, s]) => [name, s.value]))
    if (all.some((s) => !s.resting)) raf = requestAnimationFrame(frame)
  }
  $effect(() => () => cancelAnimationFrame(raf))

  untrack(() => items.forEach((a, i) => (places[a.name] = new Spring(i * LIST.row))))

  // The row the highlight is on and the way it last moved.
  let sel = $state(0)
  let way = 0
  const label = $derived(items[sel]?.runs ? words.run : words.try)
  let heard = $state('')
  const told = (a: ActionRow<Listed>) => `${a.name}, ${a.line}. ${a.runs ? words.run : words.try}.`

  // Opening, rows pour down with the rest of the list; once it is open, a row the filter brings in fades in where it
  // lands, and one it takes away fades where it is.
  let opening = true
  function row(node: HTMLElement, { i }: { i: number }, { direction }: { direction: 'in' | 'out' | 'both' }): TransitionConfig {
    if (reduced) return { duration: 120, css: (t) => `opacity:${t}` }
    if (direction === 'out') {
      node.style.transformOrigin = ''
      return { duration: EXIT.duration, easing: leaving, css: (t, u) => `opacity:${t};scale:${1 - EXIT.scale * u}` }
    }
    if (opening) return i < LIST.rows ? enter(node, { step: 2 + i }) : {}
    if (i >= LIST.rows) return {}
    return {
      delay: ENTER.delay + ENTER.stagger * Math.min(i, 3),
      duration: ENTER.duration,
      easing: entering,
      css: (t, u) => `opacity:${t};filter:blur(${ENTER.blur * u}px);scale:${FILTER_IN + (1 - FILTER_IN) * t}`,
    }
  }

  const to = (s: Spring, y: number, t: number) => (reduced ? s.jump(y) : s.to(y, 0.3, 0, t))

  // Typing filters: the selection and the scroll go back to the top, and rows that stay move up to their place.
  let shown = untrack(() => items)
  $effect.pre(() => {
    const next = items
    untrack(() => {
      if (next.length === shown.length && next.every((a, i) => a.name === shown[i].name)) return void (shown = next)
      opening = false
      const t = performance.now()
      next.forEach((a, i) => {
        const place = places[a.name]
        if (!place) places[a.name] = new Spring(i * LIST.row)
        else if (reduced || i >= LIST.rows) place.jump(i * LIST.row)
        else to(place, i * LIST.row, t)
      })
      const kept = new Set(next.map((a) => a.name))
      for (const name of Object.keys(places)) if (!kept.has(name)) delete places[name]
      shown = next
      sel = 0
      way = 0
      to(top, 0, t)
      to(bottom, LIST.row, t)
      to(scroll, 0, t)
      heard = next.length ? count() : words.none(query.trim())
      wake()
    })
  })

  const count = () => (query.trim() ? words.of(items.length, total) : words.count(total))

  // ↑ and ↓: the edge in the direction of travel leads and the other trails, so the highlight stretches from row to
  // row and gathers. Past the fifth row, the list scrolls by whole rows.
  function select(i: number) {
    if (!items.length) return
    i = Math.max(0, Math.min(items.length - 1, i))
    if (i === sel) return
    const t = performance.now()
    way = Math.sign(i - sel)
    sel = i
    const y = i * LIST.row
    if (reduced) {
      top.jump(y)
      bottom.jump(y + LIST.row)
    } else {
      const [a, b] = way > 0 ? [HL.trail, HL.lead] : [HL.lead, HL.trail]
      top.to(y, ...a, t)
      bottom.to(y + LIST.row, ...b, t)
    }
    const first = Math.round(scroll.target / LIST.row)
    if (i < first) to(scroll, y, t)
    else if (i >= first + LIST.rows) to(scroll, (i - LIST.rows + 1) * LIST.row, t)
    heard = told(items[i])
    wake()
  }

  // The chip springs its width to its label, and shrinks away when no row is left. A new label slides in 4 px from
  // where the selection went.
  let natural = $state(0)
  const chip = $derived(items.length ? natural + 1 : 0)
  $effect(() => {
    const target = chip
    untrack(() => {
      if (target === width.target) return
      if (reduced) width.jump(target)
      else {
        const grows = target > width.value
        if (!grows && width.velocity < 0) width.jump(width.value)
        width.to(target, grows ? 0.4 : 0.32, grows ? 0.15 : 0, performance.now())
      }
      wake()
    })
  })

  let said = untrack(() => label)
  $effect(() => {
    const next = label
    untrack(() => {
      if (next !== said && !reduced) {
        slide.jump(4 * (way || -1))
        slide.to(0, 0.3, 0, performance.now())
        wake()
      }
      said = next
    })
  })

  // Enter: the chip gives under the key, then the action runs, or its line goes in the bar.
  let running = false
  function run() {
    const action = items[sel]
    if (!action || running) return
    running = true
    if (!reduced) {
      const t = performance.now()
      press.to(100, 0.3, 0.3, t)
      press.kick(-80, t)
      wake()
    }
    setTimeout(() => onrun(action), reduced ? 0 : 110)
  }

  function keydown(event: KeyboardEvent) {
    // While an IME composes, its keys pick and move through its words.
    if (event.isComposing) return
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      select(sel + (event.key === 'ArrowDown' ? 1 : -1))
    } else if (event.key === 'Tab') event.preventDefault()
    else if (event.key === 'Enter') {
      event.preventDefault()
      run()
    } else if (event.key === 'Escape') {
      event.preventDefault()
      onclose()
    }
  }

  // The chip rides the leading edge, so it lands on the new row first and the ink follows it.
  const tall = $derived(drawn.bottom - drawn.top)
  const middleY = $derived(
    way > 0 ? drawn.bottom - LIST.row / 2 : way < 0 ? drawn.top + LIST.row / 2 : (drawn.top + drawn.bottom) / 2,
  )

  // In a frame on the site, the field mustn't take the page's focus.
  const focus = (node: HTMLInputElement) => {
    if (window === parent) node.focus()
  }
</script>

<div class="actions" out:exit|global>
  <input
    class="field"
    type="text"
    bind:value={query}
    placeholder={words.search}
    aria-label={words.search}
    spellcheck="false"
    autocomplete="off"
    use:focus
    onkeydown={keydown}
    in:enter|global
  />
  <span class="count" in:enter|global={{ step: 1 }}>{count()}</span>
  <div class="list" style:height="{Math.max(0, height - LIST.field - LIST.inset)}px">
    <div
      class="highlight"
      class:gone={!items.length}
      style:top="{drawn.top - drawn.scroll}px"
      style:height="{tall}px"
      style:border-radius="{Math.min(tall / 2, HL.r)}px"
      in:enter|global={{ step: 2 }}
    ></div>
    {#each items as action, i (action.name)}
      <div
        class="row"
        style:top="{(at.get(action.name) ?? i * LIST.row) - drawn.scroll}px"
        in:row|global={{ i }}
        out:row={{ i }}
      >
        <span class="slot"><Mark choice={action.choice} /></span>
        <!-- The selected row ends where the chip starts. -->
        <span class="body" style:right="{i === sel ? 14 + drawn.width : 16}px">
          <span class="name">{action.name}</span>
          <span class="line">{action.line}</span>
        </span>
      </div>
    {/each}
    {#if !items.length}
      <div class="quiet" in:row|global={{ i: 1 }} out:row={{ i: 1 }}>{words.none(query.trim())}</div>
    {/if}
    <span
      class="chip"
      style:left="{468 - drawn.width}px"
      style:top="{middleY - 14 - drawn.scroll}px"
      style:width="{drawn.width}px"
      style:scale={drawn.press / 100}
      style:visibility={drawn.width < 1.5 ? 'hidden' : undefined}
      in:enter|global={{ step: 3 }}
    >
      <span class="face" class:moving={drawn.moving}>
        <span class="label" style:translate="0 {drawn.slide}px">{label}</span>
        <span class="enter">↵</span>
      </span>
      <span class="face ghost" aria-hidden="true" bind:offsetWidth={natural}>
        <span class="label">{label}</span>
        <span class="enter">↵</span>
      </span>
    </span>
  </div>
  <span class="spoken" role="status">{heard}</span>
</div>

<style>
  /* Laid out as the clipboard history's list: rows of 40 px under the bar's own row, 6 px in from the sides. */
  .actions {
    position: absolute;
    inset: 0;
    transform-origin: 50% 0;
  }

  .field {
    position: absolute;
    top: 0;
    left: 18px;
    width: 300px;
    height: 44px;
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

  .count {
    position: absolute;
    top: 0;
    right: 18px;
    display: flex;
    align-items: center;
    height: 44px;
    color: rgb(255 255 255 / 0.45);
    font-size: 13px;
    font-weight: 500;
  }

  .list {
    position: absolute;
    top: 44px;
    left: 0;
    width: 480px;
    overflow: hidden;
  }

  .highlight {
    position: absolute;
    left: 6px;
    width: 468px;
    background: rgb(255 255 255 / 0.1);
    transition: opacity 0.2s linear;
  }

  .highlight.gone {
    opacity: 0;
    transition-duration: 0.1s;
  }

  .row {
    position: absolute;
    left: 6px;
    width: 468px;
    height: 40px;
  }

  /* The mark in the bar's 16 px slot, where the clipboard history has its glyph. */
  .slot {
    position: absolute;
    top: 12px;
    left: 12px;
  }

  /* The name from 44 px, then the line that does it, quieter, in the type of what you type. */
  .body {
    position: absolute;
    top: 0;
    left: 38px;
    display: flex;
    align-items: baseline;
    gap: 8px;
    height: 40px;
    overflow: hidden;
    line-height: 40px;
    white-space: nowrap;
  }

  .name {
    flex: none;
    color: #fff;
    font-size: 14px;
    font-weight: 500;
  }

  .line {
    min-width: 0;
    overflow: hidden;
    color: rgb(255 255 255 / 0.55);
    font: 400 13px/40px 'Cascadia Mono', Consolas, ui-monospace, monospace;
    text-overflow: ellipsis;
  }

  .quiet {
    position: absolute;
    top: 0;
    left: 18px;
    display: flex;
    align-items: center;
    height: 40px;
    color: rgb(255 255 255 / 0.5);
    font-size: 13px;
    font-weight: 500;
  }

  /* The bar's chip, 6 px in from the highlight's right end, without a mark: the row has its own. */
  .chip {
    position: absolute;
    height: 28px;
    overflow: hidden;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.14);
    font-size: 13px;
    font-weight: 500;
  }

  .face {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    padding: 0 10px 0 12px;
  }

  .ghost {
    position: absolute;
    top: 0;
    left: 0;
    width: max-content;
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

  .spoken {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* A contrast theme outlines the highlight and the chip. */
  @media (forced-colors: active) {
    .highlight,
    .chip {
      outline: 1px solid CanvasText;
    }
  }
</style>
