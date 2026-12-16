<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { open } from '@tauri-apps/plugin-dialog';
  import { tick } from 'svelte';
  import {
    getBranches,
    getCommit,
    getDiff,
    initialPath,
    onRepoChanged,
    openRepo,
    refresh,
    rowOf,
    search,
    switchBranch,
    type Branches,
    type ChangedFile,
    type CommitDetail,
    type FileDiff,
    type RepoSummary,
    type Search,
    type SwitchKind,
  } from './lib/api';
  import { ROW_H } from './lib/graph';
  import { keptScroll, RowStore } from './lib/rows.svelte';
  import CommitPanel from './lib/CommitPanel.svelte';
  import ContextMenu from './lib/ContextMenu.svelte';
  import type { MenuAction } from './lib/contextmenu';
  import DiffView from './lib/DiffView.svelte';
  import GraphView from './lib/GraphView.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import { SIDEBAR, clampWidth, dragTo, keyWidth, maxWidth, parseWidth } from './lib/layout';
  import { copiedNotice } from './lib/format';
  import { formatCount } from './lib/detail';
  import { errorText, locale, m, rereadLang, setLang, type UiError } from './lib/i18n.svelte';
  import { counter, needle, stepStart } from './lib/search';
  import { detachedTag } from './lib/sidebar';
  import { addRecent, parseRecent, recentMenu, removeRecent } from './lib/recent';
  import { parseTheme, settingsMenu } from './lib/settings';
  import * as storage from './lib/storage';

  const RECENT_KEY = 'delfos.recentRepos';
  /** Up to v0.4.0 only the last repository was remembered, here. */
  const LAST_PATH_KEY = 'delfos.lastRepo';
  const SIDEBAR_WIDTH_KEY = 'delfos.sidebarWidth';
  const SIDEBAR_COLLAPSED_KEY = 'delfos.sidebarCollapsed';
  const THEME_KEY = 'delfos.theme';

  let repo = $state<RepoSummary | null>(null);
  let store = $state<RowStore | null>(null);
  let branches = $state<Branches | null>(null);
  let loading = $state(false);
  /** An error as it came (ADR 0015): it is written when shown, so it follows a change of language. */
  let error = $state.raw<unknown>(null);
  let notice = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let graph = $state<ReturnType<typeof GraphView> | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const headTag = $derived(branches ? detachedTag(branches) : null);

  $effect(() => {
    void getCurrentWindow().setTitle(repo ? `${repo.name} — Delfos` : 'Delfos');
  });

  $effect(() => {
    document.documentElement.lang = locale.lang;
  });

  // Recent repositories, newest first; the list menu leaves out the open one.
  let recent = $state(readRecent());
  const recentItems = $derived(recentMenu(recent, repo?.path ?? null));
  let recentButton = $state<HTMLButtonElement | null>(null);
  let recentAt = $state<{ x: number; y: number } | null>(null);

  function readRecent(): string[] {
    return parseRecent(storage.load(RECENT_KEY));
  }

  function updateRecent(change: (list: string[]) => string[]) {
    // Read it again first: another window may have added its own.
    recent = change(readRecent());
    storage.save(RECENT_KEY, JSON.stringify(recent));
  }

  /** Where a menu opened from a toolbar button goes: at its right edge, so it flips left and lines up with it. */
  function below(button: HTMLElement) {
    const r = button.getBoundingClientRect();
    return { x: r.right, y: r.bottom + 4 };
  }

  /** The arrow down opens a toolbar menu too, like a menu button. */
  function arrowOpens(e: KeyboardEvent, open: boolean, toggle: () => void) {
    if (e.key === 'ArrowDown' && !open) {
      e.preventDefault();
      toggle();
    }
  }

  function toggleRecent() {
    if (recentAt || !recentButton) return closeRecent(false);
    recentAt = below(recentButton);
  }

  function closeRecent(refocus: boolean) {
    recentAt = null;
    if (refocus) recentButton?.focus();
  }

  async function openRecent(path: string) {
    closeRecent(false);
    await load(path);
    // Moved or deleted: `load` says why, and the list stops offering it.
    if (error) updateRecent((list) => removeRecent(list, path));
    // The button was disabled while loading, which took the focus away; it does nothing if it still is.
    await tick();
    recentButton?.focus();
  }

  // Settings: the theme and the language (spec 0015). The theme is the system one unless another is chosen. It is set
  // on the window, so the title bar follows it and so does the CSS, through the webview's `prefers-color-scheme`.
  let theme = $state(parseTheme(storage.load(THEME_KEY)));
  let settingsButton = $state<HTMLButtonElement | null>(null);
  let settingsAt = $state<{ x: number; y: number } | null>(null);

  $effect(() => {
    void getCurrentWindow().setTheme(theme === 'system' ? null : theme);
  });

  function toggleSettings() {
    if (settingsAt || !settingsButton) return closeSettings(false);
    settingsAt = below(settingsButton);
  }

  function closeSettings(refocus: boolean) {
    settingsAt = null;
    if (refocus) settingsButton?.focus();
  }

  function chooseSetting(action: MenuAction) {
    if (action.kind === 'theme') {
      theme = action.theme;
      storage.save(THEME_KEY, action.theme);
    } else if (action.kind === 'lang') {
      setLang(action.lang);
    }
    closeSettings(true);
  }

  // Detail panel: the selected row is shown at once; the rest of its commit is read on demand.
  let selected = $state<number | null>(null);
  let detail = $state<CommitDetail | null>(null);
  let detailError = $state<unknown>(null);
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
        .catch((e) => !stale && (detailError = e));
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
  let diffError = $state<unknown>(null);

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
        .catch((e) => !stale && (diffError = e));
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

  // Search (ADR 0014): the core answers how many commits match and which one to jump to; the graph marks what it found.
  let searchBox = $state<HTMLInputElement | null>(null);
  let query = $state('');
  let found = $state<{ needle: string; result: Search } | null>(null);
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let searchRun = 0;

  /** Counts the last search again after a reload, without moving the selection. */
  async function recount() {
    if (!found) return;
    const text = found.needle;
    const run = ++searchRun;
    try {
      const result = await search(text, selected ?? 0, true);
      if (run === searchRun) found = { needle: text, result };
    } catch (e) {
      if (run === searchRun) error = e;
    }
  }

  /** Searches from row `start`, and selects what it finds. Only the answer to the last search counts. */
  async function runSearch(start: number, forward: boolean) {
    clearTimeout(searchTimer);
    const text = needle(query);
    const run = ++searchRun;
    if (!text) {
      found = null;
      return;
    }
    try {
      const result = await search(text, start, forward);
      if (run !== searchRun) return;
      found = { needle: text, result };
      if (result.hit) graph?.jumpTo(result.hit.row);
    } catch (e) {
      if (run === searchRun) error = e;
    }
  }

  function onSearchInput(e: Event & { currentTarget: HTMLInputElement }) {
    query = e.currentTarget.value;
    clearTimeout(searchTimer);
    // Typing refines the search from the selected commit, so a result that still matches stays selected.
    searchTimer = setTimeout(() => runSearch(selected ?? 0, true), 150);
  }

  /** Goes to the next result, or the previous one, around the ends. A query not searched yet starts from the selection. */
  function step(forward: boolean) {
    if (!repo || repo.totalRows === 0 || !needle(query)) return;
    const rows = repo.totalRows;
    if (found?.needle === needle(query)) runSearch(stepStart(selected, rows, forward), forward);
    else runSearch(selected ?? (forward ? 0 : rows - 1), forward);
  }

  function clearSearch() {
    clearTimeout(searchTimer);
    searchRun++;
    query = '';
    found = null;
  }

  function onSearchKey(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      step(!e.shiftKey);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      clearSearch();
      graph?.focus();
    }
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

  /** Ctrl+B shows or hides the sidebar, as in VS Code; Ctrl+F goes to the search, and F3 to the next result. */
  function onWindowKey(e: KeyboardEvent) {
    if (!repo || e.altKey) return;
    const ctrl = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (ctrl && !e.shiftKey && key === 'b') {
      e.preventDefault();
      setCollapsed(!sidebarCollapsed);
    } else if (ctrl && !e.shiftKey && key === 'f') {
      // Also keeps the WebView from opening its own find bar, which only sees the rows on screen.
      e.preventDefault();
      searchBox?.focus();
      searchBox?.select();
    } else if (!ctrl && e.key === 'F3') {
      e.preventDefault();
      step(!e.shiftKey);
    }
  }

  function showNotice(text: string) {
    notice = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), 4000);
  }

  // One reading at a time: a change told while the repository is being read, or switched, is checked after.
  let reading = false;
  let recheck = false;
  /** The error reading the repository again left on screen (the folder was moved, say), which the next reading that
   * works takes away. */
  let readError: unknown = null;

  /** The repository may have changed (spec 0016): told by the watcher, or the window got the focus. */
  function changed() {
    if (!repo) return;
    if (reading || busy) recheck = true;
    else void reload(false);
  }

  function afterReading() {
    reading = false;
    if (recheck && !busy) {
      recheck = false;
      void reload(false);
    }
  }

  /** Opens a repository from scratch; with `jumpToHead`, the view lands on `HEAD` instead of the top. */
  async function load(path: string, jumpToHead = false) {
    reading = true;
    loading = true;
    error = null;
    try {
      const summary = await openRepo(path);
      selected = null;
      clearSearch();
      repo = summary;
      store = new RowStore(summary.totalRows);
      branches = await getBranches();
      updateRecent((list) => addRecent(list, path));
      // The list is the same component for every repository: a new one starts at the top, or on `HEAD`.
      await tick();
      if (jumpToHead && summary.headRow !== null) graph?.jumpTo(summary.headRow);
      else graph?.scrollTo(0);
    } catch (e) {
      error = e;
    } finally {
      loading = false;
      afterReading();
    }
  }

  /**
   * Reads the open repository again and keeps what is in view (spec 0016): the selected commit with its panel and diff,
   * the search, and the commit at the top of the list. Without `force` (a change told), only if its references
   * changed, and without showing that it reads.
   */
  async function reload(force: boolean) {
    if (!repo || !store) return;
    const path = repo.path;
    const keptId = selectedId;
    const top = graph?.topRow() ?? { row: 0, scrollTop: 0 };
    const topId = store.get(top.row)?.id ?? null;
    reading = true;
    if (force) {
      loading = true;
      error = null;
    }
    try {
      const summary = force ? await openRepo(path) : await refresh();
      if (readError !== null && error === readError) error = null;
      readError = null;
      if (!summary) return;
      const [row, newTop] = await Promise.all([keptId ? rowOf(keptId) : null, topId ? rowOf(topId) : null]);
      const next = new RowStore(summary.totalRows);
      const first = Math.floor(keptScroll(top.scrollTop, top.row, newTop) / ROW_H);
      const [nextBranches] = await Promise.all([
        getBranches(),
        next.preload(first - 20, first + 80),
        row === null ? null : next.preload(row, row + 1),
      ]);
      if (repo?.path !== path) return;
      // From where the list is now, in case it was scrolled while the repository was read.
      const scroll = keptScroll(graph?.topRow().scrollTop ?? 0, top.row, newTop);
      repo = summary;
      store = next;
      branches = nextBranches;
      selected = row;
      // The button opens the repository again, as far as the recent list goes (spec 0013); a change told does not.
      if (force) updateRecent((list) => addRecent(list, path));
      await tick();
      graph?.scrollTo(scroll);
      void recount();
    } catch (e) {
      error = readError = e;
    } finally {
      if (force) loading = false;
      afterReading();
    }
  }

  async function onswitch(kind: SwitchKind, name: string) {
    if (!repo || busy) return;
    busy = name;
    error = null;
    try {
      const result = await switchBranch(kind, name);
      await reload(true);
      if (repo?.headRow != null) graph?.jumpTo(repo.headRow);
      showNotice(
        result.detached
          ? m().app.detachedAtTag(result.name)
          : result.created
            ? m().app.created(result.name, name)
            : m().app.switched(result.name),
      );
    } catch (e) {
      error = e;
    } finally {
      busy = null;
      afterReading();
    }
  }

  async function oncopy(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      showNotice(copiedNotice(text));
    } catch (e) {
      error = { code: 'clipboard', detail: String(e) } satisfies UiError;
    }
  }

  async function onopenworktree(path: string) {
    await load(path, true);
    if (!error) showNotice(m().app.worktreeOpened(path));
  }

  async function pick() {
    const dir = await open({ directory: true, multiple: false, title: m().app.openDialog });
    if (typeof dir === 'string') await load(dir);
  }

  async function start() {
    const path = (await initialPath()) ?? recent[0] ?? storage.load(LAST_PATH_KEY);
    if (path) await load(path);
  }

  start();
  void onRepoChanged(changed);
</script>

<svelte:window
  bind:innerWidth
  onkeydown={onWindowKey}
  onfocus={() => {
    // Another window may have opened a repository or chosen another theme or language.
    recent = readRecent();
    theme = parseTheme(storage.load(THEME_KEY));
    rereadLang();
    // Where the folder cannot be watched, or a change was missed (spec 0016).
    changed();
  }}
/>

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
        aria-label={m().app.sidebar}
        title={sidebarCollapsed ? m().app.showSidebar : m().app.hideSidebar}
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
            {repo.head.branch ?? (headTag ? m().app.headAtTag(headTag) : `HEAD ${repo.head.target.slice(0, 7)}`)}
          </span>
        {/if}
        <span class="dim commits">{m().app.commits(repo.totalRows, formatCount(repo.totalRows))}</span>
      </div>
    {/if}

    {#if repo}
      <div class="search" class:none={found?.result.total === 0} role="search">
        <svg class="lens" viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="7" cy="7" r="4.25" />
          <path d="m10.25 10.25 3.25 3.25" />
        </svg>
        <input
          bind:this={searchBox}
          type="text"
          value={query}
          placeholder={m().search.placeholder}
          aria-label={m().search.label}
          title={m().search.title}
          spellcheck="false"
          autocomplete="off"
          oninput={onSearchInput}
          onkeydown={onSearchKey}
        />
        {#if found}
          <span class="count" role="status">{counter(found.result, selected)}</span>
          <button
            class="ghost"
            aria-label={m().search.previous}
            title={m().search.previousTitle}
            disabled={found.result.total === 0}
            onclick={() => step(false)}
          >
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4 10 4-4 4 4" /></svg>
          </button>
          <button
            class="ghost"
            aria-label={m().search.next}
            title={m().search.nextTitle}
            disabled={found.result.total === 0}
            onclick={() => step(true)}
          >
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4 6 4 4 4-4" /></svg>
          </button>
        {/if}
        {#if query}
          <button
            class="ghost"
            aria-label={m().search.clear}
            title={m().search.clearTitle}
            onclick={() => {
              clearSearch();
              searchBox?.focus();
            }}
          >
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4.5 4.5 7 7m0-7-7 7" /></svg>
          </button>
        {/if}
      </div>
    {/if}

    <div class="actions">
      <button
        bind:this={settingsButton}
        class="ghost"
        aria-label={m().settings.label}
        title={m().settings.label}
        aria-haspopup="menu"
        aria-expanded={settingsAt !== null}
        onclick={toggleSettings}
        onkeydown={(e) => arrowOpens(e, settingsAt !== null, toggleSettings)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="8" cy="8" r="2.25" />
          <path
            d="M6.9 1.75h2.2l.35 1.8 1.25.72 1.73-.6 1.1 1.9-1.38 1.2v1.45l1.38 1.2-1.1 1.9-1.73-.6-1.25.72-.35 1.8H6.9l-.35-1.8-1.25-.72-1.73.6-1.1-1.9 1.38-1.2V7.27l-1.38-1.2 1.1-1.9 1.73.6 1.25-.72Z"
          />
        </svg>
      </button>
      {#if repo}
        <button
          class="ghost"
          onclick={() => reload(true)}
          disabled={loading}
          title={m().app.reload}
          aria-label={m().app.reload}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3h-3" /></svg>
        </button>
      {/if}
      <div class="open">
        <button class="primary" onclick={pick} disabled={loading}>{m().app.open}</button>
        <button
          bind:this={recentButton}
          class="primary more"
          aria-label={m().app.recent}
          title={recentItems.length ? m().app.recent : m().app.noRecent}
          aria-haspopup="menu"
          aria-expanded={recentAt !== null}
          disabled={loading || recentItems.length === 0}
          onclick={toggleRecent}
          onkeydown={(e) => arrowOpens(e, recentAt !== null, toggleRecent)}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4 6 4 4 4-4" /></svg>
        </button>
      </div>
    </div>
  </header>

  {#if error}
    <div class="error" role="alert">
      <span>{errorText(error)}</span>
      <button class="ghost" onclick={() => (error = null)} aria-label={m().app.close}>✕</button>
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
            aria-label={m().app.sidebarWidth}
            aria-valuemin={SIDEBAR.min}
            aria-valuemax={maxWidth(innerWidth)}
            aria-valuenow={width}
            tabindex="0"
            title={m().app.splitter}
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
          <div class="empty"><p>{m().app.noCommits}</p></div>
        {:else}
          <GraphView bind:this={graph} bind:selected {repo} {store} find={found?.needle ?? ''} />
        {/if}
        {#if opened}
          <DiffView
            file={opened.file}
            diff={fileDiff}
            error={diffError === null ? null : errorText(diffError)}
            onclose={closeDiff}
          />
        {/if}
      </div>
      {#if selectedRow}
        <CommitPanel
          bind:this={panel}
          row={selectedRow}
          {detail}
          error={detailError === null ? null : errorText(detailError)}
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
        <p class="dim">{m().app.loading}</p>
      {:else}
        <h1>{m().app.welcome}</h1>
        <p class="dim">{m().app.welcomeText}</p>
        <button class="primary" onclick={pick}>{m().app.open}</button>
      {/if}
    </div>
  {/if}
</main>

{#if recentAt}
  <ContextMenu
    items={recentItems}
    x={recentAt.x}
    y={recentAt.y}
    label={m().app.recent}
    trigger={recentButton}
    onselect={(action) => action.kind === 'open-repo' && openRecent(action.path)}
    onclose={closeRecent}
  />
{/if}
{#if settingsAt}
  <ContextMenu
    items={settingsMenu(theme, locale.choice)}
    x={settingsAt.x}
    y={settingsAt.y}
    label={m().settings.label}
    trigger={settingsButton}
    onselect={chooseSetting}
    onclose={closeSettings}
  />
{/if}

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
  /* Narrower still, the number of commits gives way before the name. */
  .commits {
    flex-shrink: 10;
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
    align-items: center;
    gap: 8px;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-left: auto;
    /* In a narrow window the search gives up its width before the name of the repository does. */
    flex: 0 10 340px;
    min-width: 160px;
    height: 30px;
    padding: 0 2px 0 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  .search + .actions {
    margin-left: 0;
  }
  .actions > button,
  .open {
    flex: none;
    white-space: nowrap;
  }
  /* «Abrir repositorio…» and the arrow of the recent list, joined in one split button. */
  .open {
    display: flex;
  }
  .open > :first-child {
    border-radius: 6px 0 0 6px;
  }
  .more {
    padding: 0 6px;
    border-radius: 0 6px 6px 0;
    border-left-color: rgb(0 0 0 / 0.25);
  }
  .more svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .search:focus-within {
    outline: 2px solid color-mix(in srgb, var(--accent) 60%, transparent);
    outline-offset: -1px;
  }
  .search.none:focus-within {
    outline-color: color-mix(in srgb, var(--danger) 60%, transparent);
  }
  .search .lens {
    flex: none;
    width: 14px;
    height: 14px;
    fill: none;
    stroke: var(--text-dim);
    stroke-width: 1.6;
    stroke-linecap: round;
  }
  .search input {
    flex: 1;
    /* Without a width of its own, the input does not keep the search from shrinking. */
    width: 0;
    min-width: 0;
    height: 100%;
    padding: 0 4px;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font: inherit;
    user-select: text;
  }
  .search .count {
    flex: none;
    padding: 0 4px;
    color: var(--text-dim);
    font-size: 12px;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .search.none .count {
    color: var(--danger);
  }
  .search button {
    flex: none;
    width: 24px;
    height: 24px;
    padding: 0;
    justify-content: center;
  }
  .search button svg {
    width: 14px;
    height: 14px;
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
