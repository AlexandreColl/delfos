<script lang="ts">
  import type { ChangedFile, CommitDetail, Row, Signature } from './api';
  import ChangeLetter from './ChangeLetter.svelte';
  import { changeTitle, formatCount, moreFiles, recordedTime, reflow, showCommitter, splitPath } from './detail';
  import { initials, relativeTime, stashName } from './format';
  import { m } from './i18n.svelte';
  import { hashColor } from './palette';
  import RefBadges from './RefBadges.svelte';

  let {
    row,
    detail,
    error,
    openPath = null,
    onjump,
    onopen,
    oncopy,
    onclose,
    onescape = onclose,
  }: {
    /** The selected row: shown at once, while the rest of the commit is read. */
    row: Row;
    /** `null` while it is being read, or when reading it failed. */
    detail: CommitDetail | null;
    error: string | null;
    /** Path of the file whose diff is open, if any. */
    openPath?: string | null;
    onjump: (row: number) => void;
    /** Opens the diff of a changed file. */
    onopen: (file: ChangedFile) => void;
    oncopy: (text: string) => void;
    /** The ✕ button: closes the panel. */
    onclose: () => void;
    /** Escape: closes the panel, or the diff first when one is open. */
    onescape?: () => void;
  } = $props();

  // The detail of another commit may still be on its way: only use it when it is this row's.
  const d = $derived(detail?.id === row.id ? detail : null);
  const isStash = $derived(row.stash !== null);
  const author = $derived<Signature>(d?.author ?? { name: row.author, email: row.email, time: row.time, offset: 0 });

  // A long body shows its first lines and «Mostrar más».
  let expanded = $state(false);
  let bodyEl = $state<HTMLParagraphElement | null>(null);

  let scroller: HTMLDivElement;
  // Each commit is read from the top, not from where the long file list of the previous one was left, and with its
  // body folded, so its files stay in sight.
  $effect(() => {
    if (row.id) {
      scroller.scrollTop = 0;
      expanded = false;
    }
  });
  let overflows = $state(false);
  // Measured on screen once the folded body is drawn: only a body that does not fit gets the button.
  $effect(() => {
    void d?.body;
    if (bodyEl && !expanded) overflows = bodyEl.scrollHeight > bodyEl.clientHeight + 1;
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      onescape();
    }
  }

  /**
   * Up and down move through the files; with a diff open, it follows the focused file, so a commit can be read file
   * by file from the keyboard.
   */
  function onFilesKey(e: KeyboardEvent) {
    const files = d?.changes?.files;
    const moves: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
    const button = (e.target as HTMLElement).closest<HTMLButtonElement>('button.file');
    if (!files || !button || !(e.key in moves)) return;
    const next = files.findIndex((f) => f.path === button.dataset.path) + moves[e.key];
    if (next < 0 || next >= files.length) return;
    e.preventDefault();
    focusFile(files[next].path);
    if (openPath !== null) onopen(files[next]);
  }

  /** Gives the focus to the button of a file, e.g. after closing its diff. */
  export function focusFile(path: string) {
    const button = [...scroller.querySelectorAll<HTMLButtonElement>('button.file')].find(
      (b) => b.dataset.path === path,
    );
    button?.focus();
    button?.scrollIntoView({ block: 'nearest' });
  }
</script>

{#snippet copyIcon()}
  <svg class="copy-icon" viewBox="0 0 16 16" aria-hidden="true">
    <rect x="5" y="5" width="8.5" height="8.5" rx="1.5" /><path d="M3 10.5V3.5A1 1 0 0 1 4 2.5h6.5" />
  </svg>
{/snippet}

{#snippet person(label: string, s: Signature, exact: boolean)}
  <div class="person">
    <span class="avatar" style:--c={hashColor(s.email || s.name)} aria-hidden="true">{initials(s.name)}</span>
    <div class="who">
      <span class="dim small">{label}</span>
      <span class="name" title={s.name}>{s.name}</span>
      {#if s.email}<span class="dim ellipsis" title={s.email}>{s.email}</span>{/if}
      <span class="dim small" title={exact ? recordedTime(s) : undefined}>
        {exact ? `${recordedTime(s)} · ${relativeTime(s.time)}` : relativeTime(s.time)}
      </span>
    </div>
  </div>
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<aside class="panel" aria-label={isStash ? m().commit.stashLabel : m().commit.label} {onkeydown}>
  <header>
    <span class="title">{isStash ? m().commit.stashTitle : m().commit.title}</span>
    <button class="ghost sha" title={m().commit.copySha(row.id)} onclick={() => oncopy(row.id)}>
      {row.shortId}
      {@render copyIcon()}
    </button>
    <button class="ghost close" aria-label={m().commit.close} title={m().commit.closeTitle} onclick={onclose}>✕</button>
  </header>

  <div class="scroll" bind:this={scroller}>
    {#if row.refs.length > 0}
      <RefBadges refs={row.refs} color={row.color} all />
    {/if}
    {#if row.stash !== null}
      <span class="mono dim">{stashName(row.stash)}</span>
    {/if}

    <div class="heading">
      <h2 class="summary">{d?.summary ?? row.summary}</h2>
      <button
        class="ghost copy"
        aria-label={m().commit.copyMessage}
        title={m().commit.copyMessage}
        disabled={!d}
        onclick={() => d && oncopy(d.message)}
      >
        {@render copyIcon()}
      </button>
    </div>
    {#if d?.body}
      <div class="message">
        <p class="body" class:folded={!expanded} bind:this={bodyEl}>{reflow(d.body)}</p>
        {#if overflows}
          <button class="more" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
            {expanded ? m().commit.showLess : m().commit.showMore}
          </button>
        {/if}
      </div>
    {/if}

    <section>
      {@render person(m().commit.author, author, d !== null)}
      {#if d && showCommitter(d.author, d.committer)}
        {@render person(m().commit.committer, d.committer, true)}
      {/if}
    </section>

    <section>
      <h3>{isStash ? m().commit.savedOn : m().commit.parents(d ? d.parents.length : 2)}</h3>
      {#if error}
        <p class="error-text">{error}</p>
      {:else if !d}
        <p class="dim">{m().commit.reading}</p>
      {:else if d.parents.length === 0}
        <p class="dim">{m().commit.noParents}</p>
      {:else}
        <ul class="parents">
          {#each d.parents as p (p.id)}
            <li>
              <button
                class="parent"
                disabled={!p.place}
                title={p.place ? m().commit.goTo(p.shortId) : m().commit.notInGraph}
                onclick={() => p.place && onjump(p.place.row)}
              >
                <span class="mono">{p.shortId}</span>
                <span class="ellipsis">{p.summary}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section>
      <h3>SHA</h3>
      <p class="mono full-sha">{row.id}</p>
    </section>

    {#if d}
      <section>
        <h3>{m().commit.files}{d.changes?.total ? ` · ${formatCount(d.changes.total)}` : ''}</h3>
        {#if d.parents.length > 1}
          <p class="dim small">{m().commit.againstFirstParent(d.parents[0].shortId)}</p>
        {/if}
        {#if !d.changes}
          <p class="dim">{m().commit.shallow}</p>
        {:else if d.changes.total === 0}
          <p class="dim">{m().commit.noFiles}</p>
        {:else}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <ul class="files" onkeydown={onFilesKey}>
            {#each d.changes.files as f (`${f.kind}:${f.path}`)}
              {@const { name, dir } = splitPath(f.path)}
              <li>
                <button
                  class="file"
                  class:open={f.path === openPath}
                  data-path={f.path}
                  title={changeTitle(f)}
                  onclick={() => onopen(f)}
                >
                  <ChangeLetter kind={f.kind} />
                  <span class="path">
                    <span class="name">{name}</span>{#if dir}<span class="dir">{dir}</span>{/if}
                  </span>
                  {#if f.from}<span class="from">{m().commit.from(f.from)}</span>{/if}
                </button>
              </li>
            {/each}
          </ul>
          {#if moreFiles(d.changes)}
            <p class="dim small">{moreFiles(d.changes)}</p>
          {/if}
        {/if}
      </section>
    {/if}
  </div>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    width: 340px;
    flex: none;
    min-height: 0;
    border-left: 1px solid var(--border);
    background: var(--bg-elev);
  }
  header {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 37px;
    padding: 0 6px 0 14px;
    border-bottom: 1px solid var(--border);
  }
  .ghost {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
  }
  .ghost:hover:not(:disabled) {
    background: var(--bg-elev-2);
  }
  .ghost:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .title {
    color: var(--text-dim);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .sha {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .copy-icon {
    flex: none;
    width: 13px;
    height: 13px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
  }
  .close {
    margin-left: auto;
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .summary {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    line-height: 1.35;
    color: var(--text-strong);
    overflow-wrap: anywhere;
  }
  .heading {
    display: flex;
    align-items: flex-start;
    gap: 6px;
  }
  .heading .summary {
    flex: 1;
    min-width: 0;
  }
  /* Level with the first line of the title, without pushing it down. */
  .copy {
    flex: none;
    height: 24px;
    margin: -2px -6px 0 0;
    padding: 0 6px;
    color: var(--text-dim);
  }
  .copy:hover:not(:disabled) {
    color: var(--text);
  }
  .message {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
  }
  .body {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    line-height: 1.45;
  }
  .body.folded {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
  }
  .more {
    padding: 0;
    border: none;
    background: none;
    color: var(--accent);
    font-size: 12px;
    cursor: pointer;
  }
  .more:hover {
    text-decoration: underline;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0;
    color: var(--text-dim);
    font-size: 11px;
    font-weight: 400;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .person {
    display: flex;
    gap: 10px;
    min-width: 0;
  }
  .avatar {
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 11px;
    font-weight: 700;
    color: #fff;
    background: color-mix(in srgb, var(--c) 75%, #000);
  }
  .who {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .name {
    color: var(--text-strong);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .parents {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .parent {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .parent:hover:not(:disabled) {
    background: var(--row-hover);
    color: var(--text-strong);
  }
  .parent:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .mono {
    flex: none;
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-dim);
  }
  .files {
    list-style: none;
    margin: 0 -6px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .file {
    display: grid;
    grid-template-columns: 14px minmax(0, 1fr);
    column-gap: 8px;
    align-items: baseline;
    width: 100%;
    padding: 3px 6px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .file:hover {
    background: var(--row-hover);
  }
  .file.open {
    background: var(--row-selected);
  }
  .file:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .path,
  .from {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    color: var(--text-strong);
  }
  .dir {
    margin-left: 6px;
    color: var(--text-dim);
    font-size: 12px;
  }
  .from {
    grid-column: 2;
    color: var(--text-dim);
    font-size: 12px;
  }
  .full-sha {
    margin: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .ellipsis {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dim {
    color: var(--text-dim);
  }
  p.dim {
    margin: 0;
  }
  .small {
    font-size: 12px;
  }
  .error-text {
    margin: 0;
    color: var(--danger);
    overflow-wrap: anywhere;
  }
</style>
