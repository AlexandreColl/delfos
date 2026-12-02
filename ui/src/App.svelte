<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { tick } from 'svelte';
  import { getBranches, initialPath, openRepo, switchBranch, type Branches, type RepoSummary } from './lib/api';
  import { RowStore } from './lib/rows.svelte';
  import GraphView from './lib/GraphView.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import * as storage from './lib/storage';

  const LAST_PATH_KEY = 'delfos.lastRepo';

  let repo = $state<RepoSummary | null>(null);
  let store = $state<RowStore | null>(null);
  let branches = $state<Branches | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let graph = $state<ReturnType<typeof GraphView> | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;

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

  async function onswitch(kind: 'local' | 'remote', name: string) {
    if (!repo || busy) return;
    busy = name;
    error = null;
    try {
      const result = await switchBranch(kind, name);
      await load(repo.path, true);
      showNotice(result.created ? `Rama ${result.branch} creada desde ${name}` : `Cambiado a ${result.branch}`);
    } catch (e) {
      error = String(e);
    } finally {
      busy = null;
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
      <div class="repo" title={repo.path}>
        <span class="repo-name">{repo.name}</span>
        {#if repo.head}
          <span class="pill">{repo.head.branch ?? `HEAD ${repo.head.target.slice(0, 7)}`}</span>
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
    <div class="body">
      {#if branches}
        <Sidebar {branches} {busy} onjump={(row) => graph?.jumpTo(row)} {onswitch} {onopenworktree} />
      {/if}
      {#if repo.totalRows === 0}
        <div class="empty"><p>Este repositorio todavía no tiene commits.</p></div>
      {:else}
        {#key store}
          <GraphView bind:this={graph} {repo} {store} />
        {/key}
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
  .body {
    flex: 1;
    display: flex;
    min-height: 0;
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
