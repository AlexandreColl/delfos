<script lang="ts">
  import type { ChangedFile, FileDiff } from './api';
  import ChangeLetter from './ChangeLetter.svelte';
  import { formatCount, splitPath } from './detail';
  import { m } from './i18n.svelte';
  import { diffMessage, diffRows, lineDigits, modeChange, widestRow, type DiffRow } from './diff';

  let {
    file,
    diff,
    error,
    onclose,
  }: {
    /** The file of the changed-files list whose diff this is. */
    file: ChangedFile;
    /** `null` while it is being read, or when reading it failed. */
    diff: FileDiff | null;
    error: string | null;
    onclose: () => void;
  } = $props();

  const ROW_H = 20;
  const OVERSCAN = 30;

  const path = $derived(splitPath(file.path));
  const text = $derived(diff?.content.type === 'text' ? diff.content : null);
  const rows = $derived<DiffRow[]>(text ? diffRows(text.hunks) : []);
  const digits = $derived(text ? lineDigits(text.hunks) : 1);
  const widest = $derived(widestRow(rows));
  const message = $derived(diff ? diffMessage(diff.content) : null);
  const mode = $derived(diff ? modeChange(diff.oldMode, diff.newMode) : null);

  let scroller = $state<HTMLDivElement>();
  let scrollTop = $state(0);
  let viewportH = $state(0);
  const first = $derived(Math.max(0, Math.floor(scrollTop / ROW_H) - OVERSCAN));
  const end = $derived(Math.min(rows.length, Math.ceil((scrollTop + viewportH) / ROW_H) + OVERSCAN));
  const visible = $derived(rows.slice(first, end).map((row, i) => ({ index: first + i, row })));

  // Each file is read from its first line.
  $effect(() => {
    if (file.path && scroller) {
      scroller.scrollTop = 0;
      scrollTop = 0;
    }
  });

  const SIGN = { context: ' ', added: '+', removed: '−' } as const;

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onclose();
    }
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="diff-view" aria-label={m().diff.label(file.path)} {onkeydown}>
  <header>
    <ChangeLetter kind={file.kind} />
    <div class="title" title={file.path}>
      <span class="name">{path.name}</span>
      {#if path.dir}<span class="dim">{path.dir}</span>{/if}
      {#if file.from}<span class="dim from">{m().commit.from(file.from)}</span>{/if}
    </div>
    {#if text && (text.added > 0 || text.removed > 0)}
      <span class="stats" title={m().diff.stats}>
        <span class="plus">+{formatCount(text.added)}</span>
        <span class="minus">−{formatCount(text.removed)}</span>
      </span>
    {/if}
    <button class="ghost close" aria-label={m().diff.close} title={m().commit.closeTitle} onclick={onclose}>✕</button>
  </header>
  {#if mode}
    <p class="note">{mode}</p>
  {/if}

  {#if error}
    <p class="message error-text">{error}</p>
  {:else if !diff}
    <p class="message dim">{m().diff.reading}</p>
  {:else if message}
    <p class="message dim">{message}</p>
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      class="scroller"
      bind:this={scroller}
      bind:clientHeight={viewportH}
      onscroll={() => scroller && (scrollTop = scroller.scrollTop)}
      tabindex="0"
      role="region"
      aria-label={m().diff.lines}
      style:--digits={digits}
    >
      <div class="spacer" style:height="{rows.length * ROW_H}px" style:--widest={widest}>
        {#each visible as { index, row } (index)}
          <div class="row {row.type}" style:top="{index * ROW_H}px">
            {#if row.type === 'hunk'}
              <span class="gutter"></span><span class="text">{row.text}</span>
            {:else}
              <span class="gutter"><span>{row.old ?? ''}</span><span>{row.new ?? ''}</span></span><span class="sign">
                {SIGN[row.type]}
              </span><span class="text">{row.text}</span>
            {/if}
          </div>
        {/each}
      </div>
    </div>
    {#if text?.truncated}
      <p class="note">{m().diff.truncated(formatCount(rows.length - text.hunks.length))}</p>
    {/if}
  {/if}
</section>

<style>
  .diff-view {
    position: absolute;
    inset: 0;
    z-index: 3;
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: var(--bg);
  }
  header {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 37px;
    padding: 0 6px 0 12px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-elev);
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 8px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .name {
    color: var(--text-strong);
    font-weight: 600;
  }
  .dim {
    color: var(--text-dim);
  }
  .from {
    font-size: 12px;
  }
  .stats {
    flex: none;
    display: flex;
    gap: 8px;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .plus {
    color: var(--added);
  }
  .minus {
    color: var(--danger);
  }
  .ghost {
    display: inline-flex;
    align-items: center;
    height: 28px;
    padding: 0 8px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
  }
  .ghost:hover {
    background: var(--bg-elev-2);
  }
  .note {
    flex: none;
    margin: 0;
    padding: 6px 12px;
    border-bottom: 1px solid var(--border);
    color: var(--text-dim);
    font-size: 12px;
  }
  .message {
    margin: 0;
    padding: 24px;
    text-align: center;
  }
  .error-text {
    color: var(--danger);
    overflow-wrap: anywhere;
  }
  .scroller {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: auto;
    outline: none;
    font-family: var(--font-mono);
    font-size: 12px;
    tab-size: 4;
  }
  .spacer {
    position: relative;
    /* Gutter (two numbers and their padding), sign and the widest line, in columns of the monospace font. */
    min-width: calc((var(--digits) * 2 + 6 + var(--widest)) * 1ch + 24px);
  }
  .row {
    position: absolute;
    left: 0;
    right: 0;
    height: 20px;
    display: flex;
    align-items: center;
    white-space: pre;
    user-select: text;
  }
  .gutter {
    position: sticky;
    left: 0;
    z-index: 1;
    flex: none;
    display: flex;
    align-self: stretch;
    align-items: center;
    width: calc((var(--digits) * 2 + 4) * 1ch);
    padding-right: 1ch;
    background: var(--bg-elev);
    color: var(--text-dim);
    user-select: none;
  }
  .gutter span {
    flex: 1;
    text-align: right;
  }
  .sign {
    flex: none;
    width: 2ch;
    text-align: center;
    user-select: none;
  }
  .text {
    padding-right: 12px;
  }
  .hunk {
    color: var(--text-dim);
    background: color-mix(in srgb, var(--accent) 8%, transparent);
  }
  .hunk .text {
    padding-left: 1ch;
  }
  .added {
    background: color-mix(in srgb, var(--added) 14%, transparent);
  }
  .removed {
    background: color-mix(in srgb, var(--danger) 14%, transparent);
  }
  .added .sign {
    color: var(--added);
  }
  .removed .sign {
    color: var(--danger);
  }
  .added .gutter {
    background: color-mix(in srgb, var(--added) 14%, var(--bg-elev));
  }
  .removed .gutter {
    background: color-mix(in srgb, var(--danger) 14%, var(--bg-elev));
  }
  .scroller:focus-visible {
    box-shadow: inset 0 0 0 1px var(--accent);
  }
</style>
