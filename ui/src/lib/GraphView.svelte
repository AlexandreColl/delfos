<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import type { RepoSummary } from './api';
  import type { RowStore } from './rows.svelte';
  import { drawGraph, ROW_H, type GraphRow } from './graph';
  import {
    DEFAULT_WIDTHS,
    MESSAGE_MIN,
    SIDE,
    dragWidth,
    graphWidth,
    keyColumnWidth,
    limits,
    type Column,
  } from './columns';
  import RefBadges from './RefBadges.svelte';
  import { hashColor } from './palette';
  import { absoluteTime, initials, relativeTime, stashName } from './format';
  import { m } from './i18n.svelte';
  import { layout, saveColumns } from './layout.svelte';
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

  let scroller: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let scrollTop = $state(0);
  let viewportH = $state(0);

  // Column widths, the same in every tab. The message takes the room left.
  const widths = $derived(layout.columns);
  let drag = $state<{ column: Column; startX: number; startWidth: number; moved: boolean } | null>(null);
  const graphW = $derived(graphWidth(widths.graph, repo.maxLanes));
  const columns = $derived(
    `${widths.refs}px ${graphW}px minmax(${MESSAGE_MIN}px, 1fr) ${widths.author}px ${widths.date}px ${widths.sha}px`,
  );

  const widthOf = (column: Column) => (column === 'graph' ? graphW : widths[column]);

  /** Sets a column's width; `null` brings back its default (for the graph, fitting its lanes). */
  function setWidth(column: Column, width: number | null) {
    if (column === 'graph') widths.graph = width;
    else widths[column] = width ?? DEFAULT_WIDTHS[column];
  }

  function onEdgeDown(e: PointerEvent, column: Column) {
    if (e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { column, startX: e.clientX, startWidth: widthOf(column), moved: false };
  }

  function onEdgeMove(e: PointerEvent) {
    if (!drag || e.clientX === drag.startX) return;
    drag.moved = true;
    setWidth(drag.column, dragWidth(drag.column, drag.startWidth, e.clientX - drag.startX, repo.maxLanes));
  }

  function onEdgeUp() {
    // A click without a drag leaves the graph fitting its lanes, instead of fixing the width it has now.
    if (drag?.moved) saveColumns();
    drag = null;
  }

  function onEdgeKey(e: KeyboardEvent, column: Column) {
    // The list moves its selection with Home, End and the arrows: on an edge, those keys are the edge's.
    e.stopPropagation();
    const width = keyColumnWidth(column, widthOf(column), e.key, e.shiftKey, repo.maxLanes);
    if (width !== null) {
      e.preventDefault();
      setWidth(column, width);
      saveColumns();
    }
  }

  function resetWidth(column: Column) {
    setWidth(column, null);
    saveColumns();
  }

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

  // Light or dark, from the system or chosen in the toolbar: the canvas takes its background from the CSS.
  const dark = new MediaQuery('(prefers-color-scheme: dark)');

  $effect(() => {
    void dark.current;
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

  /** The row at the top of the view and how far the list is scrolled, to keep it in place across a reload. */
  export function topRow(): { row: number; scrollTop: number } {
    return { row: Math.floor(scroller.scrollTop / ROW_H), scrollTop: scroller.scrollTop };
  }

  /** Scrolls the list to `top` at once, without waiting for the scroll event to draw the rows there. */
  export function scrollTo(top: number) {
    scroller.scrollTop = top;
    scrollTop = scroller.scrollTop;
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

{#snippet edge(column: Column, label: string)}
  <!-- A focusable separator is an interactive widget in WAI-ARIA (the window splitter pattern), as the sidebar's edge. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="edge"
    class:start={SIDE[column] < 0}
    class:dragging={drag?.column === column}
    role="separator"
    aria-orientation="vertical"
    aria-label={m().graph.columnWidth(label)}
    aria-valuemin={limits(column, repo.maxLanes).min}
    aria-valuemax={limits(column, repo.maxLanes).max}
    aria-valuenow={widthOf(column)}
    tabindex="0"
    title={column === 'graph' ? m().graph.edgeGraph : m().graph.edge}
    onpointerdown={(e) => onEdgeDown(e, column)}
    onpointermove={onEdgeMove}
    onpointerup={onEdgeUp}
    onlostpointercapture={onEdgeUp}
    ondblclick={() => resetWidth(column)}
    onkeydown={(e) => onEdgeKey(e, column)}
  ></div>
{/snippet}

<section class="graph-view" class:resizing={drag !== null} style:--columns={columns}>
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
      <span class="cell refs-cell" role="columnheader">{m().graph.refs}{@render edge('refs', m().graph.refs)}</span>
      <span class="cell" role="columnheader">{m().graph.graph}{@render edge('graph', m().graph.graph)}</span>
      <span class="cell" role="columnheader">{m().graph.message}</span>
      <span class="cell" role="columnheader">{@render edge('author', m().graph.author)}{m().graph.author}</span>
      <span class="cell" role="columnheader">{@render edge('date', m().graph.date)}{m().graph.date}</span>
      <span class="cell" role="columnheader">{@render edge('sha', m().graph.sha)}{m().graph.sha}</span>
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
            {@const stash = row.stash === null ? null : stashName(row.stash)}
            <span
              class="cell summary"
              class:faded={row.isMerge || stash}
              title={stash ? `${stash}\n${row.summary}` : row.summary}
            >
              {#if stash}<span class="unseen">{stash}</span>{/if}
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
      <canvas
        bind:this={canvas}
        class="graph"
        style:left="{widths.refs}px"
        style:top="{first * ROW_H}px"
        aria-hidden="true"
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
    /* The columns with the message at its narrowest, the same for every row. `max-content` would make room for the whole
       message, and push the columns after it out of line. */
    min-width: min-content;
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 2;
    border-bottom: 1px solid var(--border);
    background: var(--bg-elev);
    color: var(--text-dim);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .head .cell {
    position: relative;
  }
  /* A 6 px grab area on the edge between two columns, inside the column it resizes. */
  .edge {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 1;
    width: 6px;
    cursor: col-resize;
    touch-action: none;
  }
  .edge.start {
    right: auto;
    left: 0;
  }
  .edge::after {
    content: '';
    position: absolute;
    top: 4px;
    right: 0;
    bottom: 4px;
    width: 2px;
    background: transparent;
    transition: background 0.1s ease 0.15s;
  }
  .edge.start::after {
    right: auto;
    left: 0;
  }
  .edge:hover::after,
  .edge.dragging::after {
    background: var(--accent);
  }
  .edge:focus-visible {
    outline: none;
  }
  .edge:focus-visible::after {
    background: var(--accent);
    transition: none;
  }
  /* While dragging an edge the pointer can be over any row, which have a cursor of their own. */
  .resizing,
  .resizing :global(*) {
    cursor: col-resize !important;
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
  .summary.faded {
    color: var(--text-dim);
  }
  /* For screen readers: the graph says it with the node. */
  .unseen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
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
