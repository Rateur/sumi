<script lang="ts">
  import type { TransitionConfig } from 'svelte/transition'
  import Ring from './Ring.svelte'
  import { ENTER } from '../lib/motion'
  import { GAUGES, type Gauge } from '../lib/thermal'

  // The gauges panel's content: a column of rows each for the usage and the temperatures, side by side once both have
  // rows. A row is a reading: its ring filling to it, its name and its value. The usage's rows change in place each
  // second, each ring moving on its own spring, so nothing else runs. The island's shape stays in Island.svelte, which
  // lends its content transitions.
  let {
    columns,
    reduced,
    enter,
    exit,
  }: {
    /** Each column's rows, and its name for a screen reader. One without rows takes no room. */
    columns: { id: string; label: string; rows: Gauge[] }[]
    reduced: boolean
    enter: (node: HTMLElement, params?: { step?: number }) => TransitionConfig
    exit: (node: HTMLElement, params?: { shrinks?: boolean }) => TransitionConfig
  } = $props()
</script>

<!-- Row after row comes in as content does, both columns together; the whole panel leaves at once as it closes. -->
<span
  class="gauges"
  style="--pad:{GAUGES.pad}px;--side:{GAUGES.side}px;--row:{GAUGES.row}px;--ring:{GAUGES.ring}px;--gap:{GAUGES.gap}px"
  out:exit
>
  {#each columns.filter((c) => c.rows.length) as column (column.id)}
    <span class="column" role="list" aria-label={column.label}>
      {#each column.rows.slice(0, GAUGES.max) as row, i (row.id)}
        <!-- Global: they come with the panel around them. -->
        <span class="row" role="listitem" aria-label={row.spoken} in:enter|global={{ step: i }}>
          <span class="ring" aria-hidden="true">
            <Ring
              it={{ kind: row.glyph, percent: row.fill }}
              tint={row.color}
              wait={ENTER.delay + i * ENTER.stagger}
              {reduced}
            />
          </span>
          <span class="name" aria-hidden="true">{row.name}</span>
          <span class="value" aria-hidden="true">{row.value}</span>
        </span>
      {/each}
    </span>
  {/each}
</span>

<style>
  .gauges {
    box-sizing: border-box;
    position: absolute;
    inset: 0;
    display: flex;
    gap: var(--side);
    padding: var(--pad) var(--side);
    transform-origin: 50% 0;
  }

  .column {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    min-width: 0;
  }

  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--gap);
    height: var(--row);
  }

  .ring {
    flex: none;
    width: var(--ring);
    height: var(--ring);
  }

  /* A long name is cut with an ellipsis: the value keeps its place at the right end. */
  .name {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    color: rgb(255 255 255 / 0.6);
    font-size: 13px;
    font-weight: 500;
    text-overflow: ellipsis;
  }

  /* Its figures keep their width as the usage changes each second, so the value doesn't jitter. */
  .value {
    flex: none;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
</style>
