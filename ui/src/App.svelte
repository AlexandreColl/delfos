<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { check } from '@tauri-apps/plugin-updater';
  import { tick } from 'svelte';
  import { closeRepo, initialPath, onOpenPath } from './lib/api';
  import ContextMenu from './lib/ContextMenu.svelte';
  import type { MenuAction } from './lib/contextmenu';
  import { locale, m, setLang, type UiError } from './lib/i18n.svelte';
  import { addRecent, parseRecent, removeRecent, splitRepoPath } from './lib/recent';
  import RepoView from './lib/RepoView.svelte';
  import { parseTheme, settingsMenu } from './lib/settings';
  import * as storage from './lib/storage';
  import { addTab, closeTab, openIn, openPath, savedTabs, startTabs, tabFrom, type Tab, type Tabs } from './lib/tabs';
  import { offerLabel, parseOnStart, percentOf, updateError, type Offer } from './lib/updates';

  const TABS_KEY = 'delfos.tabs';
  const RECENT_KEY = 'delfos.recentRepos';
  /** Up to v0.4.0 only the last repository was remembered, here. */
  const LAST_PATH_KEY = 'delfos.lastRepo';
  const THEME_KEY = 'delfos.theme';
  const UPDATES_KEY = 'delfos.updates';

  // The tabs (spec 0017). Each one has a RepoView, which holds everything that is only of its repository.
  let tabs = $state.raw<Tabs>({ list: [], chosen: 0 });
  const views = $state<Record<number, ReturnType<typeof RepoView> | null>>({});
  const nameOf = (tab: Tab) => (tab.path === null ? m().tabs.empty : splitRepoPath(tab.path).name);

  $effect(() => {
    const tab = tabs.list.find((t) => t.id === tabs.chosen);
    void getCurrentWindow().setTitle(tab?.path ? `${nameOf(tab)} — Delfos` : 'Delfos');
  });

  async function go(next: Tabs) {
    for (const { id } of tabs.list) if (!next.list.some((t) => t.id === id)) void closeRepo(id);
    tabs = next;
    storage.save(TABS_KEY, savedTabs(next));
    await tick();
    views[next.chosen]?.focus();
  }

  function close(tab: Tab) {
    // It goes first in the recent list, which is where to open it again.
    if (tab.path !== null && !views[tab.id]?.hasFailed()) setRecent(addRecent(recent, tab.path));
    void go(closeTab(tabs, tab.id));
  }

  async function start() {
    const path = await initialPath();
    void go(startTabs(storage.load(TABS_KEY), recent[0] ?? storage.load(LAST_PATH_KEY), path));
    // The development build never looks: it is not an installed one.
    if (updatesOnStart && !import.meta.env.DEV) void lookForUpdate(false);
  }

  void start();
  void onOpenPath((path) => go(openPath(tabs, path)));

  /** Ctrl+T, Ctrl+W, Ctrl+Tab and Ctrl+Shift+Tab, as in a browser. */
  function onWindowKey(e: KeyboardEvent) {
    if (!e.ctrlKey || e.altKey) return;
    const key = e.key.toLowerCase();
    const chosen = tabs.list.find((t) => t.id === tabs.chosen);
    if (!chosen) return;
    if (key === 'tab') void go({ ...tabs, chosen: tabFrom(tabs, chosen.id, e.shiftKey ? -1 : 1) });
    else if (key === 't' && !e.shiftKey) void go(addTab(tabs));
    else if (key === 'w' && !e.shiftKey) close(chosen);
    else return;
    e.preventDefault();
  }

  // The strip: the arrows move the focus along it, and the tab on screen is always in sight.
  let strip = $state<HTMLDivElement | null>(null);
  let innerWidth = $state(window.innerWidth);
  const tabButton = (id: number) => document.getElementById(`tab-${id}`);

  $effect(() => {
    void innerWidth;
    void tabs;
    tabButton(tabs.chosen)?.parentElement?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });

  function onStripKey(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey) return;
    const id = tabs.list.find((t) => tabButton(t.id) === document.activeElement)?.id;
    if (id === undefined) return;
    const moves: Record<string, () => number> = {
      ArrowRight: () => tabFrom(tabs, id, 1),
      ArrowLeft: () => tabFrom(tabs, id, -1),
      Home: () => tabs.list[0].id,
      End: () => tabs.list[tabs.list.length - 1].id,
    };
    if (!(e.key in moves)) return;
    e.preventDefault();
    tabButton(moves[e.key]())?.focus();
  }

  // Recent repositories, newest first.
  let recent = $state.raw(parseRecent(storage.load(RECENT_KEY)));

  function setRecent(list: string[]) {
    recent = list;
    storage.save(RECENT_KEY, JSON.stringify(list));
  }

  // Updates (spec 0019): a button in the strip offers the new version, and nothing is downloaded until it is pressed.
  const CHECK_TIMEOUT = 10_000;
  const DOWNLOAD_TIMEOUT = 10 * 60_000;
  let updatesOnStart = $state(parseOnStart(storage.load(UPDATES_KEY)));
  let offer = $state.raw<Offer | null>(null);
  const downloading = $derived(offer?.percent !== undefined);

  /** On start only a new version is told; `asked` from the menu, there is always an answer, in the tab on screen. */
  async function lookForUpdate(asked: boolean) {
    const say = (text: string | null, error: UiError | null = null) => {
      if (!asked) return;
      views[tabs.chosen]?.showNotice(text);
      views[tabs.chosen]?.showError(error);
    };
    say(m().updates.looking);
    try {
      const found = await check({ timeout: CHECK_TIMEOUT });
      if (!downloading) offer = found && { version: found.version };
      say(found ? null : m().updates.latest(await getVersion()));
      await found?.close();
    } catch (e) {
      say(null, { code: 'update-check', detail: String(e) });
    }
  }

  /** Downloads the new version and installs it, which closes Delfos; the installer opens it again. */
  async function update() {
    if (!offer || downloading) return;
    const { version } = offer;
    offer = { version, percent: null };
    views[tabs.chosen]?.showError(null);
    try {
      // Looked for again: there may be a newer one, and after a failed installation nothing is left of the last one.
      const found = await check({ timeout: CHECK_TIMEOUT });
      if (!found) {
        offer = null;
        views[tabs.chosen]?.showNotice(m().updates.latest(await getVersion()));
        return;
      }
      let size: number | undefined;
      let done = 0;
      await found.download(
        (e) => {
          if (e.event === 'Started') size = e.data.contentLength;
          else if (e.event === 'Progress') done += e.data.chunkLength;
          // One that arrives after a failure does not bring the download back.
          if (downloading) offer = { version, percent: percentOf(done, size) };
        },
        { timeout: DOWNLOAD_TIMEOUT },
      );
      // Closing now would cut a branch switch short.
      while (Object.values(views).some((view) => view?.isSwitching())) await new Promise((r) => setTimeout(r, 200));
      await found.install({ restartAfterInstall: false });
    } catch (e) {
      offer = { version };
      // Hidden by the plugin just before it starts the installer, which may not start.
      void getCurrentWindow().show();
      views[tabs.chosen]?.showError(updateError(e));
    }
  }

  // Settings: the theme and the language (spec 0015). The theme is the system one unless another is chosen. It is set
  // on the window, so the title bar follows it and so does the CSS, through the webview's `prefers-color-scheme`.
  let theme = $state(parseTheme(storage.load(THEME_KEY)));
  let settings = $state.raw<{ button: HTMLElement; x: number; y: number } | null>(null);

  $effect(() => {
    void getCurrentWindow().setTheme(theme === 'system' ? null : theme);
  });

  $effect(() => {
    document.documentElement.lang = locale.lang;
  });

  function toggleSettings(button: HTMLElement) {
    if (settings) return closeSettings(false);
    // At the right edge of the button, so the menu flips left and lines up with it.
    const r = button.getBoundingClientRect();
    settings = { button, x: r.right, y: r.bottom + 4 };
  }

  function closeSettings(refocus: boolean) {
    const button = settings?.button;
    settings = null;
    if (refocus) button?.focus();
  }

  function chooseSetting(action: MenuAction) {
    if (action.kind === 'theme') {
      theme = action.theme;
      storage.save(THEME_KEY, action.theme);
    } else if (action.kind === 'lang') {
      setLang(action.lang);
    } else if (action.kind === 'updates-on-start') {
      updatesOnStart = action.on;
      storage.save(UPDATES_KEY, action.on ? 'on' : 'off');
    } else if (action.kind === 'updates-now') {
      void lookForUpdate(true);
    }
    closeSettings(true);
  }
</script>

<!-- Captured before what has the focus sees it: some of it keeps the keys for itself. -->
<svelte:window bind:innerWidth onkeydowncapture={onWindowKey} />

<main>
  <div class="strip">
    <div
      class="tabs"
      role="tablist"
      tabindex="-1"
      aria-label={m().tabs.label}
      bind:this={strip}
      onkeydown={onStripKey}
      onwheel={(e) => strip && (strip.scrollLeft += e.deltaY || e.deltaX)}
    >
      {#each tabs.list as tab (tab.id)}
        {const chosen = $derived(tab.id === tabs.chosen)}
        {const name = $derived(nameOf(tab))}
        <!-- The middle button closes; pressing it would start the automatic scroll of the strip. -->
        <div
          class={['tab', { chosen }]}
          role="presentation"
          onmousedown={(e) => e.button === 1 && e.preventDefault()}
          onauxclick={(e) => e.button === 1 && close(tab)}
        >
          <button
            class="name"
            role="tab"
            id="tab-{tab.id}"
            aria-selected={chosen}
            aria-controls="view-{tab.id}"
            tabindex={chosen ? 0 : -1}
            title={tab.path ?? name}
            onclick={() => go({ ...tabs, chosen: tab.id })}
          >
            {name}
          </button>
          <button
            class="icon"
            tabindex="-1"
            aria-label={m().tabs.close(name)}
            title={m().tabs.closeTitle}
            onclick={() => close(tab)}
          >
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4.5 4.5 7 7m0-7-7 7" /></svg>
          </button>
        </div>
      {/each}
    </div>
    <button class="icon add" aria-label={m().tabs.empty} title={m().tabs.add} onclick={() => go(addTab(tabs))}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>
    </button>
    <!-- Read out when a new version is found, not at every step of its download. -->
    <span class="unseen" role="status">{offer ? m().updates.available(offer.version) : ''}</span>
    {#if offer}
      <button class="update" title={m().updates.hint} aria-disabled={downloading} onclick={update}>
        {offerLabel(offer)}
      </button>
    {/if}
  </div>

  <div class="views">
    {#each tabs.list as tab (tab.id)}
      {const chosen = $derived(tab.id === tabs.chosen)}
      <RepoView
        bind:this={views[tab.id]}
        {tab}
        {chosen}
        {recent}
        settingsOpen={settings !== null}
        onsettings={toggleSettings}
        onpick={(path) => go(openIn(tabs, tab.id, path))}
        onopened={(path) => setRecent(addRecent(recent, path))}
        onforget={(path) => setRecent(removeRecent(recent, path))}
        onopenworktree={(path) => go(openPath(tabs, path, true))}
      />
    {/each}
  </div>
</main>

{#if settings}
  <ContextMenu
    items={settingsMenu(theme, locale.choice, updatesOnStart, !import.meta.env.DEV && !downloading)}
    x={settings.x}
    y={settings.y}
    label={m().settings.label}
    trigger={settings.button}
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
  .strip {
    flex: none;
    display: flex;
    align-items: center;
    gap: 4px;
    height: 38px;
    padding: 0 8px;
    background: var(--bg-strip);
  }
  /* As wide as its tabs, so the + follows the last one, until they have to shrink; then it scrolls. */
  .tabs {
    display: flex;
    align-self: flex-end;
    gap: 2px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab {
    display: flex;
    align-items: center;
    width: 200px;
    min-width: 96px;
    height: 32px;
    padding-right: 4px;
    border-radius: 8px 8px 0 0;
    color: var(--text-dim);
  }
  .tab:hover {
    background: color-mix(in srgb, var(--bg-elev) 55%, transparent);
  }
  .tab.chosen {
    background: var(--bg-elev);
    color: var(--text-strong);
  }
  button {
    border: none;
    background: transparent;
    cursor: pointer;
  }
  .name {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 4px 0 12px;
    border-radius: 8px 8px 0 0;
    overflow: hidden;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chosen .name {
    font-weight: 600;
  }
  .name:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border-radius: 5px;
    color: var(--text-dim);
  }
  .add {
    width: 28px;
    height: 28px;
  }
  .icon:hover {
    background: var(--bg-elev-2);
    color: var(--text-strong);
  }
  .icon svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
  }
  .update {
    flex: none;
    height: 26px;
    margin-left: auto;
    padding: 0 12px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--text-strong);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .update:hover {
    background: color-mix(in srgb, var(--accent) 34%, transparent);
  }
  .update:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .update[aria-disabled='true'] {
    background: var(--bg-elev);
    color: var(--text-dim);
    cursor: default;
  }
  .unseen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .views {
    position: relative;
    flex: 1;
    min-height: 0;
  }
</style>
