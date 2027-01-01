<script lang="ts">
  // One tab (spec 0017): a repository and everything on screen that is only its own or, in an empty tab, what opens one.
  // It stays mounted while another tab is in front, so it comes back as it was left.

  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount, tick, untrack } from 'svelte';
  import {
    getBranches,
    getCommit,
    getDiff,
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
  } from './api';
  import { ROW_H } from './graph';
  import { keptScroll, RowStore } from './rows.svelte';
  import CommitPanel from './CommitPanel.svelte';
  import DiffView from './DiffView.svelte';
  import GraphView from './GraphView.svelte';
  import Sidebar from './Sidebar.svelte';
  import {
    SIDEBAR,
    clampWidth,
    dragTo,
    keyWidth,
    layout,
    maxWidth,
    setSidebarCollapsed,
    setSidebarWidth,
  } from './layout.svelte';
  import { copiedNotice } from './format';
  import { formatCount } from './detail';
  import { errorText, m, type UiError } from './i18n.svelte';
  import { counter, needle, stepStart } from './search';
  import { detachedTag } from './sidebar';
  import { splitRepoPath } from './recent';
  import type { Tab } from './tabs';

  let {
    tab,
    chosen,
    recent,
    settingsOpen,
    onsettings,
    onpick,
    onopened,
    onforget,
    onopenworktree,
  }: {
    tab: Tab;
    /** It is the tab on screen. */
    chosen: boolean;
    /** The recent repositories, newest first, also those open in other tabs. */
    recent: string[];
    settingsOpen: boolean;
    /** Opens or closes the settings menu, which is of the window, under the button of this tab. */
    onsettings: (button: HTMLElement) => void;
    /** A repository was picked in this tab, which has none. */
    onpick: (path: string) => void;
    /** A repository was opened: it goes first in the recent list. */
    onopened: (path: string) => void;
    /** A repository picked in the recent list could not be opened. */
    onforget: (path: string) => void;
    /** A worktree was chosen in the sidebar: it has its own tab. */
    onopenworktree: (path: string) => void;
  } = $props();

  let repo = $state<RepoSummary | null>(null);
  let store = $state<RowStore | null>(null);
  let branches = $state<Branches | null>(null);
  let loading = $state(false);
  /** The repository of the tab could not be opened. */
  let failed = $state(false);
  /** An error as it came (ADR 0015): it is written when shown, so it follows a change of language. */
  let error = $state.raw<unknown>(null);
  let notice = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let graph = $state<ReturnType<typeof GraphView> | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const headTag = $derived(branches ? detachedTag(branches) : null);

  // Without a repository, the tab offers to open one: with the dialog, or one of the recent list.
  let openButton = $state<HTMLButtonElement | null>(null);
  let fromRecent = false;

  async function pick() {
    const dir = await open({ directory: true, multiple: false, title: m().app.openDialog });
    if (typeof dir === 'string') onpick(dir);
  }

  function pickRecent(path: string) {
    fromRecent = true;
    onpick(path);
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
      getCommit(tab.id, id)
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
      getDiff(tab.id, current.id, current.file.path, current.file.from)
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
      const result = await search(tab.id, text, selected ?? 0, true);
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
      const result = await search(tab.id, text, start, forward);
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

  // Branch sidebar: its width and whether it is collapsed are the same in every tab. The Sidebar stays mounted while
  // collapsed, so the filter and the open folders survive.
  let innerWidth = $state(window.innerWidth);
  let drag = $state<{ startX: number; startWidth: number; collapsed: boolean } | null>(null);
  let sidebarToggle = $state<HTMLButtonElement | null>(null);
  const width = $derived(clampWidth(layout.sidebarWidth, innerWidth));
  const sidebarHidden = $derived(drag ? drag.collapsed : layout.sidebarCollapsed);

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
    if (!next.collapsed) layout.sidebarWidth = next.width;
  }

  function onSplitterUp() {
    if (!drag) return;
    if (drag.collapsed) {
      // Reopening brings back the width it had before the drag.
      layout.sidebarWidth = drag.startWidth;
      setSidebarCollapsed(true);
    } else {
      setSidebarWidth(layout.sidebarWidth);
    }
    drag = null;
  }

  async function collapseFromKeyboard() {
    setSidebarCollapsed(true);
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
      setSidebarWidth(next);
    }
  }

  /** Ctrl+B shows or hides the sidebar, as in VS Code; Ctrl+F goes to the search, and F3 to the next result. */
  function onWindowKey(e: KeyboardEvent) {
    if (!chosen || !repo || e.altKey) return;
    const ctrl = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (ctrl && !e.shiftKey && key === 'b') {
      e.preventDefault();
      setSidebarCollapsed(!layout.sidebarCollapsed);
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

  /** Says something for a moment, or takes away what it said. */
  export function showNotice(text: string | null) {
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

  /**
   * The repository may have changed (spec 0016): told by the watcher, or the window got the focus, or the tab was chosen.
   * Behind another tab it is not read, because choosing it checks.
   */
  function changed() {
    if (!chosen || !repo) return;
    if (reading || busy) recheck = true;
    else void reload(false);
  }

  function afterReading() {
    reading = false;
    if (recheck && !busy) {
      recheck = false;
      changed();
    }
  }

  // The repository is read the first time the tab is chosen, and when one is picked in it, which replaces the tab.
  let shown: Tab | null = null;
  $effect(() => {
    if (!chosen) return;
    const current = tab;
    untrack(() => {
      if (current === shown) return changed();
      shown = current;
      if (current.path !== null) void load(current.path);
    });
  });

  onMount(() => {
    const stop = onRepoChanged((id) => {
      if (id === tab.id) changed();
    });
    return () => void stop.then((f) => f());
  });

  /** Opens the repository of the tab. The view starts at the top; on `HEAD` for a worktree opened from another tab. */
  async function load(path: string) {
    reading = true;
    loading = true;
    failed = false;
    error = null;
    try {
      const summary = await openRepo(tab.id, path);
      branches = await getBranches(tab.id);
      repo = summary;
      store = new RowStore(tab.id, summary.totalRows);
      onopened(path);
      await tick();
      if (tab.worktree) {
        if (summary.headRow !== null) graph?.jumpTo(summary.headRow);
        showNotice(m().app.worktreeOpened(path));
      }
      // To the list, from the button that opened it, which is gone, or from its tab in the strip.
      const active = document.activeElement;
      if (chosen && (active === document.body || active?.id === `tab-${tab.id}`)) focus();
    } catch (e) {
      error = e;
      failed = true;
      if (fromRecent) onforget(path);
    } finally {
      fromRecent = false;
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
    const { id } = tab;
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
      const summary = force ? await openRepo(id, path) : await refresh(id);
      if (readError !== null && error === readError) error = null;
      readError = null;
      if (!summary) return;
      const [row, newTop] = await Promise.all([keptId ? rowOf(id, keptId) : null, topId ? rowOf(id, topId) : null]);
      const next = new RowStore(id, summary.totalRows);
      const first = Math.floor(keptScroll(top.scrollTop, top.row, newTop) / ROW_H);
      const [nextBranches] = await Promise.all([
        getBranches(id),
        next.preload(first - 20, first + 80),
        row === null ? null : next.preload(row, row + 1),
      ]);
      // From where the list is now, in case it was scrolled while the repository was read.
      const scroll = keptScroll(graph?.topRow().scrollTop ?? 0, top.row, newTop);
      repo = summary;
      store = next;
      branches = nextBranches;
      selected = row;
      // The button opens the repository again, as far as the recent list goes (spec 0013); a change told does not.
      if (force) onopened(path);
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
      const result = await switchBranch(tab.id, kind, name);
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

  /** Puts the focus in what the tab shows, when the tab is chosen. */
  export function focus() {
    if (graph) graph.focus();
    else openButton?.focus();
  }

  export function hasFailed(): boolean {
    return failed;
  }

  export function isSwitching(): boolean {
    return busy !== null;
  }

  let told: UiError | null = null;

  /** Shows an error that is of the window, not of this repository; `null` takes the last one away, if it is still there. */
  export function showError(e: UiError | null) {
    if (e !== null || error === told) error = e;
    told = e;
  }
</script>

<!-- A change can be missed where the date of a file is kept with little precision (spec 0016). -->
<svelte:window bind:innerWidth onkeydown={onWindowKey} onfocus={changed} />

<div class={['view', { behind: !chosen }]} role="tabpanel" id="view-{tab.id}" aria-labelledby="tab-{tab.id}">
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
        aria-pressed={!layout.sidebarCollapsed}
        aria-label={m().app.sidebar}
        title={layout.sidebarCollapsed ? m().app.showSidebar : m().app.hideSidebar}
        onclick={() => setSidebarCollapsed(!layout.sidebarCollapsed)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <rect x="1.75" y="2.75" width="12.5" height="10.5" rx="1.5" />
          <path d="M6.25 2.75v10.5" />
          {#if !layout.sidebarCollapsed}<path class="filled" d="M2.5 3.5h3v9h-3z" />{/if}
        </svg>
      </button>
      <div class="repo" title={repo.path}>
        <span class="repo-name">{repo.name}</span>
        {#if repo.head}
          <span class="pill">
            {repo.head.branch ?? (headTag ? m().app.headAtTag(headTag) : `HEAD ${repo.head.target.slice(0, 7)}`)}
          </span>
        {/if}
        <span class="dim commits">{m().app.commits(repo.commits, formatCount(repo.commits))}</span>
      </div>
    {/if}

    {#if repo}
      <div class={['search', { none: found?.result.total === 0 }]} role="search">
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
        class="ghost"
        aria-label={m().settings.label}
        title={m().settings.label}
        aria-haspopup="menu"
        aria-expanded={settingsOpen}
        onclick={(e) => onsettings(e.currentTarget)}
        onkeydown={(e) => {
          // The arrow down opens it too, like a menu button.
          if (e.key !== 'ArrowDown' || settingsOpen) return;
          e.preventDefault();
          onsettings(e.currentTarget);
        }}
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
    <div class={['body', { resizing: drag !== null }]}>
      {#if branches}
        <div class={['side', { hidden: sidebarHidden }]} style:width="{width}px">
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
            ondblclick={() => setSidebarWidth(SIDEBAR.default)}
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
  {:else if loading}
    <div class="empty"><p class="dim">{m().app.loading}</p></div>
  {:else if tab.path === null || failed}
    <div class="empty">
      {#if tab.path !== null}
        <h1>{m().app.notOpened(splitRepoPath(tab.path).name)}</h1>
        <p class="dim">{tab.path}</p>
        <button class="retry" onclick={() => tab.path !== null && load(tab.path)}>{m().app.retry}</button>
      {:else}
        <h1>{m().app.welcome}</h1>
        <p class="dim">{m().app.welcomeText}</p>
      {/if}
      <button bind:this={openButton} class="primary" onclick={pick}>{m().app.open}</button>
      {#if recent.length > 0}
        <h2 id="recent-{tab.id}">{m().app.recent}</h2>
        <ul class="recent" aria-labelledby="recent-{tab.id}">
          {#each recent as path (path)}
            {const { name, folder } = $derived(splitRepoPath(path))}
            <li>
              <button class="ghost" title={path} onclick={() => pickRecent(path)}>
                <span class="recent-name">{name}</span><span class="dim">{folder}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
</div>

<style>
  .view {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
  }
  /* Hidden but laid out: it keeps its scroll, and a repository can finish reading, measure and scroll behind. */
  .behind {
    visibility: hidden;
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
  .actions > button {
    flex: none;
    white-space: nowrap;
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
    justify-content: safe center;
    gap: 8px;
    min-height: 0;
    overflow: auto;
    text-align: center;
    padding: 24px;
  }
  .empty > :global(*) {
    flex: none;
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
  .empty h2 {
    margin: 24px 0 0;
    color: var(--text-dim);
    font-size: 12px;
    font-weight: 500;
  }
  .retry {
    border-color: var(--border);
    background: var(--bg-elev-2);
  }
  .recent {
    width: min(480px, 100%);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .recent button {
    width: 100%;
    gap: 10px;
  }
  .recent-name {
    flex: none;
    max-width: 60%;
    color: var(--text-strong);
  }
  .recent span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
