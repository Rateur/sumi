<script lang="ts" module>
  import { CAPTURE_GLYPHS } from '../lib/capture'
  import { GLYPHS } from '../lib/clipboard'
  import { ASSISTANTS, type App, type Choice, type Target } from '../lib/intent'
  import { SLIDERS } from '../lib/settings'
  import { THERMOMETER } from '../lib/thermal'
  import { METER } from '../lib/usage'
  import { DRAWINGS, type Glyph } from '../lib/weather'

  /** An app from the list, with the color of the monogram that stands in until its icon loads. Start's apps have
   * the id Rust opens them by, and their icon once it is read. */
  export type Listed = App & { color: string; id?: string; icon?: Icon | null }
  type Icon = { side: number; rgba: string }

  /** A file, its corner folded, on 16 units: a typed path's own icon is never read, as it could point elsewhere. */
  const FILE = 'M4.5 2.5h4.5l3 3v8h-7.5zM9 2.5v3h3'

  /** The updates' arrow into a tray, on 16 units: on the chip, in the list and on the island as one installs. */
  export const UPDATE = 'M8 2.5v7.5M4.8 7 8 10.2 11.2 7M3 13.5h10'

  // Monograms for the assistants, until their icons ship.
  const MARKS: Record<Target, string> = {
    claude: '#D97757',
    chatgpt: '#10A37F',
    gemini: '#4285F4',
    perplexity: '#20808D',
    search: '#5F6368',
  }

  /**
   * What fills the 16 px icon slot: the app's icon, a monogram, a link for a website, a file or a folder, a
   * clock, a battery, a thermometer, a meter for the usage, a cloud for the weather, the clipboard, the capture's loupe,
   * the sliders of Sumi's settings and of Windows' pages, an equals sign for a sum, a letter for big type, an arrow into
   * a tray for the updates, or the timer's amber ring. `drawing` is a path on 16 units.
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
    if (choice.kind === 'site') return { drawing: GLYPHS.link }
    if (choice.kind === 'path') return { drawing: choice.place.folder ? GLYPHS.path : FILE }
    if (choice.kind === 'none' || choice.kind === 'files') return { drawing: GLYPHS.path }
    if (choice.kind === 'clipboard') return { drawing: GLYPHS.clip }
    if (choice.kind === 'capture') return { drawing: CAPTURE_GLYPHS.loupe }
    if (choice.kind === 'settings' || choice.kind === 'page') return { drawing: SLIDERS }
    if (choice.kind === 'temperature') return { drawing: THERMOMETER }
    if (choice.kind === 'usage') return { drawing: METER }
    if (choice.kind === 'calc') return { drawing: 'M3.5 6h9M3.5 10h9' }
    if (choice.kind === 'large') return { drawing: 'M3 13.5 8 2.5l5 11M4.8 9.5h6.4' }
    if (choice.kind === 'update') return { drawing: UPDATE }
    return {}
  }
</script>

<script lang="ts">
  import { paintIcon } from './PrivacyCard.svelte'

  // The 16 px slot a choice's mark fills, on the bar's chip and in its list of actions.
  let { choice }: { choice: Choice<Listed> } = $props()
  const mark = $derived(markOf(choice))
</script>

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

<style>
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

  /* The slot keeps its colors in a contrast theme, and a white glyph takes the text colour, so it shows on a light
     theme's island too. */
  @media (forced-colors: active) {
    .mark {
      forced-color-adjust: none;
    }

    .mark svg.clock,
    .mark svg.battery,
    .mark svg.sky,
    .mark svg.drawn {
      stroke: CanvasText;
    }
  }
</style>
