<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { tick } from 'svelte';
  import {
    getBranches,
    getCommit,
    getDiff,
    initialPath,
    openRepo,
    switchBranch,
    type Branches,
    type ChangedFile,
    type CommitDetail,
    type FileDiff,
    type RepoSummary,
    type SwitchKind,
  } from './lib/api';
  import { RowStore } from './lib/rows.svelte';
  import CommitPanel from './lib/CommitPanel.svelte';
  import DiffView from './lib/DiffView.svelte';
  import GraphView from './lib/GraphView.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import { SIDEBAR, clampWidth, dragTo, keyWidth, maxWidth, parseWidth } from './lib/layout';
  import { copiedNotice } from './lib/format';
  import { detachedTag } from './lib/sidebar';
  import * as storage from './lib/storage';

  const LAST_PATH_KEY = 'delfos.lastRepo';
  const SIDEBAR_WIDTH_KEY = 'delfos.sidebarWidth';
  const SIDEBAR_COLLAPSED_KEY = 'delfos.sidebarCollapsed';

  let repo = $state<RepoSummary | null>(null);
  let store = $state<RowStore | null>(null);
  let branches = $state<Branches | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let graph = $state<ReturnType<typeof GraphView> | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const headTag = $derived(branches ? detachedTag(branches) : null);

  // Detail panel: the selected row is shown at once; the rest of its commit is read on demand.
  let selected = $state<number | null>(null);
  let detail = $state<CommitDetail | null>(null);
  let detailError = $state<string | null>(null);
  const selectedRow = $derived(selected !== null ? store?.get(selected) : undefined);
  const selectedId = $derived(selectedRow?.id ?? null);

  $effect(() => {
    const id = selectedId;
    // Read again after a reload: the parents may be on other rows.
    const current = store;
    detailError = null;
    if (!id || !current) return;
    let stale = false;
    // Moving with the arrow keys selects many rows in a row: only read where it stops.
    const timer = setTimeout(() => {
      getCommit(id)
        .then((d) => !stale && (detail = d))
        .catch((e) => !stale && (detailError = String(e)));
    }, 120);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  function closeDetail() {
    selected = null;
    graph?.focus();
  }

  // Diff of one file of the selected commit, over the graph (ADR 0013). It belongs to the commit it was opened from.
  let panel = $state<ReturnType<typeof CommitPanel> | null>(null);
  let opened = $state<{ id: string; file: ChangedFile } | null>(null);
  let fileDiff = $state<FileDiff | null>(null);
  let diffError = $state<string | null>(null);

  $effect(() => {
    if (opened && opened.id !== selectedId) opened = null;
  });

  $effect(() => {
    const current = opened;
    fileDiff = null;
    diffError = null;
    if (!current) return;
    let stale = false;
    // Going through the files with the arrow keys opens many in a row: only read where it stops.
    const timer = setTimeout(() => {
      getDiff(current.id, current.file.path, current.file.from)
        .then((d) => !stale && (fileDiff = d))
        .catch((e) => !stale && (diffError = String(e)));
    }, 80);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  function openDiff(file: ChangedFile) {
    if (selectedId) opened = { id: selectedId, file };
  }

  function closeDiff() {
    const path = opened?.file.path;
    opened = null;
    if (path) panel?.focusFile(path);
  }

  // Branch sidebar: its width and whether it is collapsed are remembered between sessions. The
  // Sidebar stays mounted while collapsed, so the filter and the open folders survive.
  let innerWidth = $state(window.innerWidth);
  let sidebarWidth = $state(parseWidth(storage.load(SIDEBAR_WIDTH_KEY)));
  let sidebarCollapsed = $state(storage.load(SIDEBAR_COLLAPSED_KEY) === '1');
  let drag = $state<{ startX: number; startWidth: number; collapsed: boolean } | null>(null);
  let sidebarToggle = $state<HTMLButtonElement | null>(null);
  const width = $derived(clampWidth(sidebarWidth, innerWidth));
  const sidebarHidden = $derived(drag ? drag.collapsed : sidebarCollapsed);

  function setCollapsed(value: boolean) {
    sidebarCollapsed = value;
    storage.save(SIDEBAR_COLLAPSED_KEY, value ? '1' : '0');
  }

  function setWidth(value: number) {
    sidebarWidth = value;
    storage.save(SIDEBAR_WIDTH_KEY, String(value));
  }

  function onSplitterDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { startX: e.clientX, startWidth: width, collapsed: false };
  }

  function onSplitterMove(e: PointerEvent) {
    if (!drag) return;
    const next = dragTo(drag.startWidth, e.clientX - drag.startX, innerWidth);
    drag.collapsed = next.collapsed;
    if (!next.collapsed) sidebarWidth = next.width;
  }

  function onSplitterUp() {
    if (!drag) return;
    if (drag.collapsed) {
      // Reopening brings back the width it had before the drag.
      sidebarWidth = drag.startWidth;
      setCollapsed(true);
    } else {
      setWidth(sidebarWidth);
    }
    drag = null;
  }

  async function collapseFromKeyboard() {
    setCollapsed(true);
    // The splitter that had the focus is gone; the toolbar button brings the sidebar back.
    await tick();
    sidebarToggle?.focus();
  }

  function onSplitterKey(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      collapseFromKeyboard();
      return;
    }
    const next = keyWidth(width, e.key, e.shiftKey, innerWidth);
    if (next !== null) {
      e.preventDefault();
      setWidth(next);
    }
  }

  /** Ctrl+B shows or hides the sidebar, as in VS Code. */
  function onWindowKey(e: KeyboardEvent) {
    if (!repo || !(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey || e.key.toLowerCase() !== 'b') return;
    e.preventDefault();
    setCollapsed(!sidebarCollapsed);
  }

  function showNotice(text: string) {
    notice = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), 4000);
  }

  /** Opens a repository; with `jumpToHead`, the view lands on `HEAD` instead of the top. */
  async function load(path: string, jumpToHead = false) {
    loading = true;
    error = null;
    try {
      const summary = await openRepo(path);
      selected = null;
      repo = summary;
      store = new RowStore(summary.totalRows);
      branches = await getBranches();
      storage.save(LAST_PATH_KEY, path);
      if (jumpToHead && summary.headRow !== null) {
        await tick();
        graph?.jumpTo(summary.headRow);
      }
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  async function onswitch(kind: SwitchKind, name: string) {
    if (!repo || busy) return;
    busy = name;
    error = null;
    try {
      const result = await switchBranch(kind, name);
      await load(repo.path, true);
      showNotice(
        result.detached
          ? `HEAD desacoplado en el tag ${result.name}`
          : result.created
            ? `Rama ${result.name} creada desde ${name}`
            : `Cambiado a ${result.name}`,
      );
    } catch (e) {
      error = String(e);
    } finally {
      busy = null;
    }
  }

  async function oncopy(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      showNotice(copiedNotice(text));
    } catch (e) {
      error = `No se ha podido copiar al portapapeles: ${e}`;
    }
  }

  async function onopenworktree(path: string) {
    await load(path, true);
    if (!error) showNotice(`Abierto el worktree ${path}`);
  }

  async function pick() {
    const dir = await open({ directory: true, multiple: false, title: 'Abrir repositorio git' });
    if (typeof dir === 'string') await load(dir);
  }

  async function start() {
    const path = (await initialPath()) ?? storage.load(LAST_PATH_KEY);
    if (path) await load(path);
  }

  start();
</script>

<svelte:window bind:innerWidth onkeydown={onWindowKey} />

<main>
  <header class="toolbar">
    <div class="brand">
      <svg viewBox="0 0 512 512" aria-hidden="true">
        <path d="M190 96 V416" stroke="#2ec4d6" stroke-width="48" stroke-linecap="round" fill="none" />
        <path
          d="M190 340 C190 280 322 290 322 220 V150"
          stroke="#b86bff"
          stroke-width="48"
          stroke-linecap="round"
          fill="none"
        />
        <circle cx="190" cy="140" r="50" fill="#2ec4d6" />
        <circle cx="322" cy="150" r="50" fill="#b86bff" />
        <circle cx="190" cy="380" r="50" fill="#2ec4d6" />
      </svg>
      <span>Delfos</span>
    </div>

    {#if repo}
      <button
        bind:this={sidebarToggle}
        class="ghost"
        aria-pressed={!sidebarCollapsed}
        aria-label="Menú de ramas"
        title={sidebarCollapsed ? 'Mostrar el menú de ramas (Ctrl+B)' : 'Ocultar el menú de ramas (Ctrl+B)'}
        onclick={() => setCollapsed(!sidebarCollapsed)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <rect x="1.75" y="2.75" width="12.5" height="10.5" rx="1.5" />
          <path d="M6.25 2.75v10.5" />
          {#if !sidebarCollapsed}<path class="filled" d="M2.5 3.5h3v9h-3z" />{/if}
        </svg>
      </button>
      <div class="repo" title={repo.path}>
        <span class="repo-name">{repo.name}</span>
        {#if repo.head}
          <span class="pill">
            {repo.head.branch ?? (headTag ? `HEAD en ${headTag}` : `HEAD ${repo.head.target.slice(0, 7)}`)}
          </span>
        {/if}
        <span class="dim">{repo.totalRows.toLocaleString('es-ES')} commits</span>
      </div>
    {/if}

    <div class="actions">
      {#if repo}
        <button class="ghost" onclick={() => repo && load(repo.path)} disabled={loading} title="Recargar">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3h-3" /></svg>
        </button>
      {/if}
      <button class="primary" onclick={pick} disabled={loading}>Abrir repositorio…</button>
    </div>
  </header>

  {#if error}
    <div class="error" role="alert">
      <span>{error}</span>
      <button class="ghost" onclick={() => (error = null)} aria-label="Cerrar">✕</button>
    </div>
  {/if}
  {#if notice}
    <div class="notice" role="status">{notice}</div>
  {/if}

  {#if repo && store}
    <div class="body" class:resizing={drag !== null}>
      {#if branches}
        <div class="side" class:hidden={sidebarHidden} style:width="{width}px">
          <Sidebar {branches} {busy} onjump={(row) => graph?.jumpTo(row)} {onswitch} {onopenworktree} {oncopy} />
        </div>
        {#if !sidebarHidden || drag}
          <!-- A focusable separator is an interactive widget in WAI-ARIA (the window splitter pattern),
               but Svelte's a11y rules treat the separator role as non-interactive. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div
            class="splitter"
            role="separator"
            aria-orientation="vertical"
            aria-label="Ancho del menú de ramas"
            aria-valuemin={SIDEBAR.min}
            aria-valuemax={maxWidth(innerWidth)}
            aria-valuenow={width}
            tabindex="0"
            title="Arrastra para cambiar el ancho, o hasta el borde para ocultarlo. Doble clic: ancho por defecto"
            onpointerdown={onSplitterDown}
            onpointermove={onSplitterMove}
            onpointerup={onSplitterUp}
            onlostpointercapture={onSplitterUp}
            ondblclick={() => setWidth(SIDEBAR.default)}
            onkeydown={onSplitterKey}
          ></div>
        {/if}
      {/if}
      <div class="center">
        {#if repo.totalRows === 0}
          <div class="empty"><p>Este repositorio todavía no tiene commits.</p></div>
        {:else}
          {#key store}
            <GraphView bind:this={graph} bind:selected {repo} {store} />
          {/key}
        {/if}
        {#if opened}
          <DiffView file={opened.file} diff={fileDiff} error={diffError} onclose={closeDiff} />
        {/if}
      </div>
      {#if selectedRow}
        <CommitPanel
          bind:this={panel}
          row={selectedRow}
          {detail}
          error={detailError}
          openPath={opened?.file.path ?? null}
          onjump={(row) => graph?.jumpTo(row)}
          onopen={openDiff}
          {oncopy}
          onclose={closeDetail}
          onescape={opened ? closeDiff : closeDetail}
        />
      {/if}
    </div>
  {:else}
    <div class="empty">
      {#if loading}
        <p class="dim">Cargando repositorio…</p>
      {:else}
        <h1>Visualiza las ramas de un repositorio</h1>
        <p class="dim">Abre una carpeta con un repositorio git para ver su historial.</p>
        <button class="primary" onclick={pick}>Abrir repositorio…</button>
      {/if}
    </div>
  {/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .toolbar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 16px;
    height: 48px;
    padding: 0 12px 0 16px;
    background: var(--bg-elev);
    border-bottom: 1px solid var(--border);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 600;
    color: var(--text-strong);
  }
  .brand svg {
    width: 22px;
    height: 22px;
  }
  .repo {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding-left: 16px;
    border-left: 1px solid var(--border);
  }
  .repo-name {
    font-weight: 600;
    color: var(--text-strong);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pill {
    padding: 2px 8px;
    border-radius: 10px;
    background: var(--bg-elev-2);
    font-size: 12px;
    white-space: nowrap;
  }
  .dim {
    color: var(--text-dim);
    white-space: nowrap;
  }
  .actions {
    margin-left: auto;
    display: flex;
    gap: 8px;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 12px;
    border-radius: 6px;
    border: 1px solid transparent;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .primary {
    background: var(--accent);
    color: #fff;
    font-weight: 500;
  }
  .primary:hover:not(:disabled) {
    filter: brightness(1.1);
  }
  .ghost {
    background: transparent;
    padding: 0 8px;
  }
  .ghost:hover:not(:disabled) {
    background: var(--bg-elev-2);
  }
  .ghost svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ghost svg .filled {
    fill: currentColor;
    stroke: none;
    opacity: 0.45;
  }
  .ghost[aria-pressed='true'] {
    color: var(--text-strong);
  }
  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .body.resizing {
    cursor: col-resize;
    user-select: none;
  }
  .center {
    position: relative;
    flex: 1;
    display: flex;
    min-width: 0;
    min-height: 0;
  }
  .side {
    flex: none;
    display: flex;
    min-height: 0;
  }
  .side.hidden {
    display: none;
  }
  /* A 7 px grab area centred on the sidebar's border; it takes no room in the layout. */
  .splitter {
    flex: none;
    position: relative;
    z-index: 1;
    width: 7px;
    margin: 0 -4px 0 -3px;
    cursor: col-resize;
    touch-action: none;
  }
  .splitter::after {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: 2px;
    width: 3px;
    background: transparent;
    transition: background 0.1s ease 0.15s;
  }
  .splitter:hover::after,
  .resizing .splitter::after {
    background: var(--accent);
  }
  .splitter:focus-visible {
    outline: none;
  }
  .splitter:focus-visible::after {
    background: var(--accent);
    transition: none;
  }
  .notice {
    padding: 6px 16px;
    background: color-mix(in srgb, var(--accent) 15%, var(--bg));
    border-bottom: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    color: var(--text-strong);
  }
  .error {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 8px 6px 16px;
    background: color-mix(in srgb, var(--danger) 15%, var(--bg));
    border-bottom: 1px solid color-mix(in srgb, var(--danger) 40%, transparent);
    color: var(--text-strong);
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    text-align: center;
    padding: 24px;
  }
  .empty h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--text-strong);
  }
  .empty p {
    margin: 0 0 12px;
  }
</style>
