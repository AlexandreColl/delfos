<script lang="ts">
  import type { RepoSummary } from './api';
  import type { RowStore } from './rows.svelte';
  import { drawGraph, GRAPH_PAD, LANE_W, ROW_H, type GraphRow } from './graph';
  import RefBadges from './RefBadges.svelte';
  import { hashColor } from './palette';
  import { absoluteTime, initials, relativeTime } from './format';
  import { marks, shaMark } from './search';

  let {
    repo,
    store,
    selected = $bindable(null),
    find = '',
  }: {
    repo: RepoSummary;
    store: RowStore;
    /** Selected row; the detail panel shows its commit. */
    selected?: number | null;
    /** What the last search looked for, as `needle` gives it: marked in the message, the author and the SHA. */
    find?: string;
  } = $props();

  const OVERSCAN = 20;
  const REFS_W = 190;
  const MAX_GRAPH_W = 480;

  let scroller: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let scrollTop = $state(0);
  let viewportH = $state(0);

  const graphW = $derived(Math.min(MAX_GRAPH_W, Math.max(1, repo.maxLanes) * LANE_W + GRAPH_PAD * 2));
  const columns = $derived(`${REFS_W}px ${graphW}px minmax(220px, 1fr) 170px 130px 80px`);

  // Window of rows rendered: what is on screen plus some overscan on each side.
  const first = $derived(Math.max(0, Math.floor(scrollTop / ROW_H) - OVERSCAN));
  const end = $derived(Math.min(repo.totalRows, Math.ceil((scrollTop + viewportH) / ROW_H) + OVERSCAN));
  const visible = $derived.by<GraphRow[]>(() => {
    const out: GraphRow[] = [];
    for (let i = first; i < end; i++) out.push({ index: i, row: store.get(i) });
    return out;
  });

  $effect(() => {
    store.ensure(first, end);
  });

  $effect(() => {
    const background = getComputedStyle(scroller).getPropertyValue('--bg').trim() || '#16181d';
    drawGraph(canvas, visible, graphW, background);
  });

  function select(index: number) {
    selected = Math.max(0, Math.min(repo.totalRows - 1, index));
    // The sticky header covers one row height at the top of the viewport.
    const top = selected * ROW_H;
    const visibleH = scroller.clientHeight - ROW_H;
    if (top < scroller.scrollTop) scroller.scrollTop = top;
    else if (top + ROW_H > scroller.scrollTop + visibleH) scroller.scrollTop = top + ROW_H - visibleH;
  }

  /** Selects a row and scrolls so it sits in the middle of the view (used by the sidebar). */
  export function jumpTo(index: number) {
    selected = Math.max(0, Math.min(repo.totalRows - 1, index));
    const visibleH = scroller.clientHeight - ROW_H;
    scroller.scrollTop = Math.max(0, selected * ROW_H - visibleH / 2 + ROW_H / 2);
  }

  function onKeydown(e: KeyboardEvent) {
    const page = Math.max(1, Math.floor(scroller.clientHeight / ROW_H) - 1);
    const current = selected ?? -1;
    const moves: Record<string, number> = {
      ArrowDown: current + 1,
      ArrowUp: current - 1,
      PageDown: current + page,
      PageUp: current - page,
      Home: 0,
      End: repo.totalRows - 1,
    };
    if (e.key in moves && repo.totalRows > 0) {
      e.preventDefault();
      select(moves[e.key]);
    } else if (e.key === 'Escape' && selected !== null) {
      // Clearing the selection also closes the detail panel.
      e.preventDefault();
      selected = null;
    }
  }

  /** Gives the focus back to the list, e.g. after closing the detail panel. */
  export function focus() {
    scroller.focus();
  }
</script>

{#snippet marked(text: string)}
  {#each marks(text, find) as part, i (i)}{#if part.mark}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}
{/snippet}

<section class="graph-view" style:--columns={columns}>
  <div
    class="scroller"
    bind:this={scroller}
    bind:clientHeight={viewportH}
    onscroll={() => (scrollTop = scroller.scrollTop)}
    onkeydown={onKeydown}
    tabindex="0"
    role="grid"
    aria-rowcount={repo.totalRows}
  >
    <header class="row head" role="row">
      <span class="cell refs-cell" role="columnheader">Rama / Tag</span>
      <span class="cell" role="columnheader">Grafo</span>
      <span class="cell" role="columnheader">Mensaje</span>
      <span class="cell" role="columnheader">Autor</span>
      <span class="cell" role="columnheader">Fecha</span>
      <span class="cell" role="columnheader">SHA</span>
    </header>
    <div class="spacer" style:height="{repo.totalRows * ROW_H}px">
      {#each visible as { index, row } (index)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div
          class="row"
          class:selected={selected === index}
          class:head-row={row?.isHead}
          style:top="{index * ROW_H}px"
          role="row"
          tabindex="-1"
          aria-rowindex={index + 1}
          aria-selected={selected === index}
          onclick={() => select(index)}
        >
          {#if row}
            {@const sha = Math.min(shaMark(row.id, find), row.shortId.length)}
            <span class="cell refs-cell"><RefBadges refs={row.refs} color={row.color} /></span>
            <span class="cell"></span>
            <span class="cell summary" class:merge={row.isMerge} title={row.summary}>
              {@render marked(row.summary)}
            </span>
            <span class="cell author" title={row.email}>
              <span class="avatar" style:--c={hashColor(row.email || row.author)}>{initials(row.author)}</span>
              <span class="ellipsis">{@render marked(row.author)}</span>
            </span>
            <span class="cell dim" title={absoluteTime(row.time)}>{relativeTime(row.time)}</span>
            <span class="cell sha" title={row.id}>
              {#if sha}<mark>{row.shortId.slice(0, sha)}</mark>{row.shortId.slice(sha)}{:else}{row.shortId}{/if}
            </span>
          {:else}
            <span class="cell"></span>
            <span class="cell"></span>
            <span class="cell"><span class="skeleton" style:width="{40 + ((index * 37) % 45)}%"></span></span>
            <span class="cell"><span class="skeleton" style:width="60%"></span></span>
            <span class="cell"><span class="skeleton" style:width="50%"></span></span>
            <span class="cell"><span class="skeleton" style:width="70%"></span></span>
          {/if}
        </div>
      {/each}
      <canvas bind:this={canvas} class="graph" style:left="{REFS_W}px" style:top="{first * ROW_H}px" aria-hidden="true"
      ></canvas>
    </div>
  </div>
</section>

<style>
  .graph-view {
    display: flex;
    flex-direction: column;
    min-height: 0;
    /* Shrink next to the detail panel and scroll sideways, instead of pushing the panel out. */
    min-width: 0;
    flex: 1;
  }
  .row {
    display: grid;
    grid-template-columns: var(--columns);
    align-items: center;
    height: 28px;
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 2;
    min-width: max-content;
    border-bottom: 1px solid var(--border);
    background: var(--bg-elev);
    color: var(--text-dim);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .scroller {
    position: relative;
    flex: 1;
    overflow: auto;
    outline: none;
  }
  .spacer {
    position: relative;
    min-width: 100%;
  }
  .spacer .row {
    position: absolute;
    left: 0;
    right: 0;
    min-width: max-content;
    cursor: default;
  }
  .spacer .row:hover {
    background: var(--row-hover);
  }
  .spacer .row.selected {
    background: var(--row-selected);
  }
  .scroller:focus-visible .row.selected {
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .graph {
    position: absolute;
    pointer-events: none;
  }
  .cell {
    min-width: 0;
    padding: 0 10px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .refs-cell {
    padding-right: 4px;
  }
  .summary {
    color: var(--text-strong);
  }
  .summary.merge {
    color: var(--text-dim);
  }
  .head-row .summary {
    font-weight: 600;
  }
  .author {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .avatar {
    flex: none;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 9px;
    font-weight: 700;
    color: #fff;
    background: color-mix(in srgb, var(--c) 75%, #000);
  }
  .ellipsis {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .dim {
    color: var(--text-dim);
  }
  .sha {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-dim);
  }
  mark {
    border-radius: 2px;
    background: var(--mark);
    color: inherit;
  }
  .skeleton {
    display: block;
    height: 8px;
    border-radius: 4px;
    background: var(--bg-elev-2);
  }
</style>
