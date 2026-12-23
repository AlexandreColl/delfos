// The tabs (spec 0017): the open repositories in order, and which one is on screen. A tab never changes, it is
// replaced: that is how its view knows that it has a repository to read.

import { pathsIn, samePath } from './recent';

export interface Tab {
  /** Goes in every command, so an answer is always of the tab that asked (ADR 0017). Not used again once closed. */
  readonly id: number;
  /** `null` in an empty tab. */
  readonly path: string | null;
  /** A worktree opened from the sidebar of another tab: its view lands on `HEAD`. */
  readonly worktree?: boolean;
}

export interface Tabs {
  readonly list: readonly Tab[];
  /** Id of the tab on screen. */
  readonly chosen: number;
}

let lastId = 0;

/** A new tab on the right of all, on screen: an empty one, or one that opens `path`. */
export function addTab(tabs: Tabs, path: string | null = null, worktree = false): Tabs {
  const tab = { id: ++lastId, path, worktree };
  return { list: [...tabs.list, tab], chosen: tab.id };
}

const tabOf = (tabs: Tabs, path: string) => tabs.list.find((t) => t.path !== null && samePath(t.path, path));

/** Goes to the tab of a repository, or opens it in a new one. */
export function openPath(tabs: Tabs, path: string, worktree = false): Tabs {
  const open = tabOf(tabs, path);
  return open ? { ...tabs, chosen: open.id } : addTab(tabs, path, worktree);
}

/** Opens a repository in the empty tab where it was picked, or goes to the tab that has it and closes the empty one. */
export function openIn(tabs: Tabs, id: number, path: string): Tabs {
  const open = tabOf(tabs, path);
  if (open && open.id !== id) return { list: tabs.list.filter((t) => t.id !== id), chosen: open.id };
  return { list: tabs.list.map((t) => (t.id === id ? { id, path } : t)), chosen: id };
}

/** Closes a tab. If it was on screen, the one on its right takes its place, or the one on its left when it was the last. */
export function closeTab(tabs: Tabs, id: number): Tabs {
  const at = tabs.list.findIndex((t) => t.id === id);
  const list = tabs.list.filter((t) => t.id !== id);
  if (list.length === 0) return addTab({ list, chosen: 0 });
  return { list, chosen: tabs.chosen === id ? list[Math.min(at, list.length - 1)].id : tabs.chosen };
}

/** The tab `step` places away from `id`, around the ends. */
export function tabFrom(tabs: Tabs, id: number, step: 1 | -1): number {
  const n = tabs.list.length;
  return tabs.list[(tabs.list.findIndex((t) => t.id === id) + step + n) % n].id;
}

/**
 * What is remembered between sessions: the repositories, and the position of the one on screen. An empty tab is not
 * remembered; when it is the one on screen, its place is taken as when it is closed.
 */
export function savedTabs(tabs: Tabs): string {
  const paths = tabs.list.flatMap((t) => t.path ?? []);
  const at = tabs.list.findIndex((t) => t.id === tabs.chosen);
  const before = tabs.list.slice(0, at).filter((t) => t.path !== null).length;
  return JSON.stringify({ paths, chosen: Math.max(0, Math.min(before, paths.length - 1)) });
}

function parseSaved(raw: string | null): { paths: string[]; chosen: number } | null {
  try {
    const value = JSON.parse(raw ?? 'null') as { paths?: unknown; chosen?: unknown } | null;
    if (!Array.isArray(value?.paths)) return null;
    return { paths: pathsIn(value.paths), chosen: typeof value.chosen === 'number' ? value.chosen : 0 };
  } catch {
    return null;
  }
}

/**
 * The tabs on start: the remembered ones, plus the repository Delfos was started with, on screen. With nothing
 * remembered (up to v0.5.0 there were no tabs) and no repository given, the last one opened.
 */
export function startTabs(saved: string | null, last: string | null, path: string | null): Tabs {
  const { paths, chosen } = parseSaved(saved) ?? { paths: last && !path ? [last] : [], chosen: 0 };
  let tabs: Tabs = { list: [], chosen: 0 };
  for (const p of paths) tabs = openPath(tabs, p);
  tabs = { ...tabs, chosen: (tabs.list[chosen] ?? tabs.list[0])?.id ?? 0 };
  if (path) return openPath(tabs, path);
  return tabs.list.length > 0 ? tabs : addTab(tabs);
}
