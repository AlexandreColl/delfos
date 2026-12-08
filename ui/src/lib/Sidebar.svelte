<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import type { Branches, LocalBranch, Place, RemoteBranch, SwitchKind, TagInfo } from './api';
  import ContextMenu from './ContextMenu.svelte';
  import {
    localMenu,
    primaryLocal,
    primaryTag,
    remoteMenu,
    tagMenu,
    worktreeMenu,
    type MenuAction,
    type MenuItem,
  } from './contextmenu';
  import { laneColor } from './palette';
  import { aheadBehind, detachedTag, filterBranches, flatRemotes, groupLocal, remotePrefix } from './sidebar';

  let {
    branches,
    busy,
    onjump,
    onswitch,
    onopenworktree,
    oncopy,
  }: {
    branches: Branches;
    /** Name of the branch or tag being checked out, while git runs. */
    busy: string | null;
    onjump: (row: number) => void;
    onswitch: (kind: SwitchKind, name: string) => void;
    onopenworktree: (path: string) => void;
    oncopy: (text: string) => void;
  } = $props();

  let query = $state('');
  const collapsed = new SvelteSet<string>();
  const view = $derived(filterBranches(branches, query));
  const localItems = $derived(groupLocal(view.local));
  const remoteCount = $derived(view.remotes.reduce((n, g) => n + g.branches.length, 0));
  const flat = $derived(flatRemotes(branches));
  const headTag = $derived(detachedTag(branches));
  const flowLabel = $derived(
    branches.flow.source === 'config'
      ? 'gitflow'
      : branches.flow.source === 'convention'
        ? 'gitflow (por nombres)'
        : null,
  );

  // While filtering, everything that matches is shown, even inside collapsed folders.
  const isOpen = (key: string) => query.trim() !== '' || !collapsed.has(key);
  function toggle(key: string) {
    if (collapsed.has(key)) collapsed.delete(key);
    else collapsed.add(key);
  }

  function jump(place: Place | null) {
    if (place) onjump(place.row);
  }

  function run(action: MenuAction) {
    switch (action.kind) {
      case 'switch-local':
        return onswitch('local', action.name);
      case 'switch-remote':
        return onswitch('remote', action.name);
      case 'switch-tag':
        return onswitch('tag', action.name);
      case 'open-worktree':
        return onopenworktree(action.path);
      case 'jump':
        return onjump(action.row);
      case 'copy':
        return oncopy(action.text);
    }
  }

  function activateLocal(b: LocalBranch) {
    const action = primaryLocal(b);
    if (action) run(action);
  }

  function activateTag(t: TagInfo) {
    const action = primaryTag(t);
    if (action) run(action);
  }

  // Context menu (right click, the Menu key or Shift+F10) on a sidebar entry.
  let menu = $state<{
    /** Which entry it was opened on, to keep that row highlighted. */
    key: string;
    items: MenuItem[];
    label: string;
    x: number;
    y: number;
    trigger: HTMLElement;
  } | null>(null);

  function openMenu(e: MouseEvent, key: string, label: string, items: MenuItem[]) {
    e.preventDefault();
    const trigger = e.currentTarget as HTMLElement;
    const r = trigger.getBoundingClientRect();
    // From the keyboard there is no pointer: open it under the entry instead.
    const atPointer = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
    menu = { key, items, label, x: atPointer ? e.clientX : r.left + 24, y: atPointer ? e.clientY : r.bottom, trigger };
  }

  function closeMenu(refocus: boolean) {
    const trigger = menu?.trigger;
    menu = null;
    if (refocus) trigger?.focus();
  }

  function choose(action: MenuAction) {
    closeMenu(true);
    run(action);
  }

  /** Ctrl+Enter does what a double click does. */
  function onKey(e: KeyboardEvent, action: () => void) {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      action();
    }
  }

  function localTitle(b: LocalBranch): string {
    const lines = [b.name];
    if (b.upstream)
      lines.push(b.upstream.gone ? `Sigue a ${b.upstream.name}, que ya no existe` : `Sigue a ${b.upstream.name}`);
    if (b.current) lines.push('Rama actual');
    else if (b.worktree) lines.push(`Abierta en otro worktree: ${b.worktree}`, 'Doble clic para abrir ese worktree');
    else lines.push('Doble clic (o Ctrl+Enter) para cambiar a esta rama');
    return lines.join('\n');
  }

  function tagTitle(t: TagInfo): string {
    const lines = [t.name, t.annotated ? 'Anotado' : 'Ligero'];
    if (t.message) lines.push(t.message);
    lines.push(
      t.current ? 'HEAD está en este tag' : 'Doble clic (o Ctrl+Enter) para cambiar a este tag (HEAD desacoplado)',
    );
    return lines.join('\n');
  }
</script>

{#snippet icon(name: string)}
  <svg viewBox="0 0 16 16" aria-hidden="true" class="icon">
    {#if name === 'branch'}
      <circle cx="4.5" cy="3.5" r="1.5" /><circle cx="4.5" cy="12.5" r="1.5" /><circle cx="11.5" cy="5.5" r="1.5" />
      <path d="M4.5 5v6M11.5 7c0 2.5-2 3-7 4" />
    {:else if name === 'check'}
      <path d="M3 8.5l3 3 7-7" />
    {:else if name === 'laptop'}
      <rect x="2.5" y="3" width="11" height="7.5" rx="1" /><path d="M1 13h14" />
    {:else if name === 'cloud'}
      <path d="M4.5 12.5h7.2a2.8 2.8 0 0 0 .3-5.6 4 4 0 0 0-7.7-.9A3.3 3.3 0 0 0 4.5 12.5z" />
    {:else if name === 'worktree'}
      <path d="M1.5 4.5v8h10M4 2.5h3l1.5 1.5h5v6.5H4z" />
    {:else if name === 'tag'}
      <path d="M2 2.5h5.5l6.5 6.5-5 5-6.5-6.5z" /><circle cx="5.2" cy="5.7" r="0.9" />
    {:else if name === 'detached'}
      <circle cx="8" cy="8" r="2.5" /><path d="M8 1.5v4M8 10.5v4" />
    {:else if name === 'chevron'}
      <path d="M6 4l4 4-4 4" />
    {/if}
  </svg>
{/snippet}

{#snippet section(key: string, label: string, iconName: string, count: number, extra: string | null = null)}
  <button class="section" onclick={() => toggle(key)} aria-expanded={isOpen(key)}>
    <span class="chevron" class:open={isOpen(key)}>{@render icon('chevron')}</span>
    {@render icon(iconName)}
    <span>{label}</span>
    {#if extra}<span class="flow">{extra}</span>{/if}
    <span class="count">{count}</span>
  </button>
{/snippet}

{#snippet localRow(b: LocalBranch, indent: boolean, label: string)}
  <button
    class="item"
    class:indent
    class:current={b.current}
    class:busy={busy === b.name}
    class:menu-open={menu?.key === `local:${b.name}`}
    style:--c={b.place ? laneColor(b.place.color) : 'transparent'}
    title={localTitle(b)}
    onclick={() => jump(b.place)}
    ondblclick={() => activateLocal(b)}
    onkeydown={(e) => onKey(e, () => activateLocal(b))}
    oncontextmenu={(e) => openMenu(e, `local:${b.name}`, b.name, localMenu(b, busy !== null))}
  >
    {@render icon(b.current ? 'check' : 'branch')}
    <span class="name">{label}</span>
    <span class="meta">
      {#if b.upstream?.gone}
        <span class="warn">remota borrada</span>
      {:else}
        {aheadBehind(b)}
      {/if}
      {#if b.worktree}<span title={b.worktree}>{@render icon('worktree')}</span>{/if}
      {#if b.upstream && !b.upstream.gone}{@render icon('cloud')}{/if}
    </span>
  </button>
{/snippet}

{#snippet remoteRow(b: RemoteBranch, flat: boolean)}
  <button
    class="item"
    class:indent={!flat}
    class:has-local={b.hasLocal}
    class:busy={busy === b.name}
    class:menu-open={menu?.key === `remote:${b.name}`}
    style:--c={b.place ? laneColor(b.place.color) : 'transparent'}
    title={b.hasLocal
      ? `${b.name}\nDoble clic para cambiar a la rama local ${b.short}`
      : `${b.name}\nDoble clic para crear la rama local ${b.short} y cambiar a ella`}
    onclick={() => jump(b.place)}
    ondblclick={() => onswitch('remote', b.name)}
    onkeydown={(e) => onKey(e, () => onswitch('remote', b.name))}
    oncontextmenu={(e) => openMenu(e, `remote:${b.name}`, b.name, remoteMenu(b, busy !== null))}
  >
    {@render icon('branch')}
    <span class="name">
      {#if flat}<span class="prefix">{remotePrefix(b)}</span>{/if}{b.short}
    </span>
  </button>
{/snippet}

<aside class="sidebar" aria-label="Ramas">
  <div class="filter">
    <input type="search" placeholder="Filtrar ramas" bind:value={query} aria-label="Filtrar ramas y tags" />
  </div>

  <div class="scroll">
    {#if branches.detached}
      <div
        class="item current static"
        title={headTag
          ? `HEAD apunta al commit del tag ${headTag} (${branches.detached.slice(0, 7)}), no a una rama`
          : 'HEAD apunta a un commit, no a una rama'}
      >
        {@render icon('detached')}
        <span class="name">
          {headTag ? `HEAD desacoplado en ${headTag}` : `HEAD desacoplado (${branches.detached.slice(0, 7)})`}
        </span>
      </div>
    {/if}

    {@render section('local', 'Local', 'laptop', view.local.length, flowLabel)}
    {#if isOpen('local')}
      {#each localItems as item (item.type === 'branch' ? item.branch.name : `folder:${item.name}`)}
        {#if item.type === 'branch'}
          {@render localRow(item.branch, false, item.branch.name)}
        {:else}
          {@const key = `local/${item.name}`}
          <button class="item folder" onclick={() => toggle(key)} aria-expanded={isOpen(key)}>
            <span class="chevron" class:open={isOpen(key)}>{@render icon('chevron')}</span>
            <span class="name">{item.name}</span>
            <span class="meta">{item.branches.length}</span>
          </button>
          {#if isOpen(key)}
            {#each item.branches as b (b.name)}
              {@render localRow(b, true, b.short)}
            {/each}
          {/if}
        {/if}
      {/each}
      {#if view.local.length === 0}<p class="empty">Sin ramas locales</p>{/if}
    {/if}

    {@render section('remote', 'Remotas', 'cloud', remoteCount)}
    {#if isOpen('remote')}
      {#if flat}
        {#each view.remotes[0]?.branches ?? [] as b (b.name)}
          {@render remoteRow(b, true)}
        {/each}
      {:else}
        {#each view.remotes as group (group.name)}
          {@const key = `remote/${group.name}`}
          <button class="item folder" onclick={() => toggle(key)} aria-expanded={isOpen(key)}>
            <span class="chevron" class:open={isOpen(key)}>{@render icon('chevron')}</span>
            <span class="name">{group.name}</span>
            <span class="meta">{group.branches.length}</span>
          </button>
          {#if isOpen(key)}
            {#each group.branches as b (b.name)}
              {@render remoteRow(b, false)}
            {/each}
          {/if}
        {/each}
      {/if}
      {#if remoteCount === 0}<p class="empty">Sin ramas remotas</p>{/if}
    {/if}

    {#if branches.worktrees.length > 1}
      {@render section('worktrees', 'Worktrees', 'worktree', view.worktrees.length)}
      {#if isOpen('worktrees')}
        {#each view.worktrees as w (w.path)}
          <button
            class="item"
            class:current={w.current}
            class:menu-open={menu?.key === `worktree:${w.path}`}
            style:--c={w.place ? laneColor(w.place.color) : 'transparent'}
            title={`${w.path}${w.current ? '\nAbierto ahora' : '\nDoble clic para abrir este worktree'}`}
            onclick={() => jump(w.place)}
            ondblclick={() => !w.current && onopenworktree(w.path)}
            onkeydown={(e) => onKey(e, () => !w.current && onopenworktree(w.path))}
            oncontextmenu={(e) => openMenu(e, `worktree:${w.path}`, w.name, worktreeMenu(w, busy !== null))}
          >
            {@render icon(w.current ? 'check' : 'worktree')}
            <span class="name">{w.main ? `${w.name} (principal)` : w.name}</span>
            <span class="meta mono">{w.branch ?? 'desacoplado'}</span>
          </button>
        {/each}
      {/if}
    {/if}

    {@render section('tags', 'Tags', 'tag', view.tags.length)}
    {#if isOpen('tags')}
      {#each view.tags as t (t.name)}
        <button
          class="item"
          class:current={t.current}
          class:busy={busy === t.name}
          class:menu-open={menu?.key === `tag:${t.name}`}
          style:--c={t.place ? laneColor(t.place.color) : 'transparent'}
          title={tagTitle(t)}
          onclick={() => jump(t.place)}
          ondblclick={() => activateTag(t)}
          onkeydown={(e) => onKey(e, () => activateTag(t))}
          oncontextmenu={(e) => openMenu(e, `tag:${t.name}`, t.name, tagMenu(t, busy !== null))}
        >
          {@render icon(t.current ? 'check' : 'tag')}
          <span class="name">{t.name}</span>
          <span class="meta">{t.annotated ? 'anotado' : 'ligero'}</span>
        </button>
      {/each}
      {#if view.tags.length === 0}<p class="empty">Sin tags</p>{/if}
    {/if}
  </div>
</aside>

{#if menu}
  <ContextMenu items={menu.items} x={menu.x} y={menu.y} label={menu.label} onselect={choose} onclose={closeMenu} />
{/if}

<style>
  /* The width is set by the container in App (resizable); the sidebar fills it. */
  .sidebar {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--border);
    background: var(--bg-elev);
  }
  .filter {
    padding: 8px;
  }
  .filter input {
    width: 100%;
    height: 28px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }
  .filter input:focus {
    outline: 2px solid color-mix(in srgb, var(--accent) 60%, transparent);
    outline-offset: -1px;
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding-bottom: 12px;
  }
  .section,
  .item {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    min-width: 0;
    height: 26px;
    padding: 0 10px 0 12px;
    border: none;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .section {
    margin-top: 6px;
    color: var(--text-dim);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .item {
    position: relative;
    color: var(--text);
  }
  .item::before {
    content: '';
    position: absolute;
    left: 4px;
    top: 7px;
    bottom: 7px;
    width: 3px;
    border-radius: 2px;
    background: var(--c, transparent);
  }
  .item.indent {
    padding-left: 30px;
  }
  .item.menu-open {
    background: var(--bg-elev-2);
  }
  .item:hover,
  .section:hover {
    background: var(--row-hover);
  }
  .item:focus-visible,
  .section:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .item.current {
    background: var(--row-selected);
    color: var(--text-strong);
    font-weight: 600;
  }
  .item.static {
    cursor: default;
  }
  .item.has-local {
    color: var(--text-dim);
  }
  /* `origin/` in a remote branch without a folder: the eye goes to the part that changes. */
  .prefix {
    color: var(--text-dim);
  }
  .item.busy {
    opacity: 0.6;
    cursor: progress;
  }
  .item.folder {
    color: var(--text-dim);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 50%;
    overflow: hidden;
    color: var(--text-dim);
    font-size: 11px;
    font-weight: 400;
    white-space: nowrap;
  }
  .mono {
    font-family: var(--font-mono);
    text-overflow: ellipsis;
  }
  .warn {
    color: #e8a33d;
  }
  .count {
    margin-left: auto;
    color: var(--text-dim);
  }
  .flow {
    padding: 0 5px;
    border-radius: 4px;
    background: var(--bg-elev-2);
    text-transform: none;
    letter-spacing: 0;
  }
  .chevron {
    display: inline-flex;
    transition: transform 0.12s ease;
  }
  .chevron.open {
    transform: rotate(90deg);
  }
  .icon {
    flex: none;
    width: 13px;
    height: 13px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .empty {
    margin: 2px 0 4px;
    padding: 0 12px 0 30px;
    color: var(--text-dim);
    font-size: 12px;
  }
</style>
