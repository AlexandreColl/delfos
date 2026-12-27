import type { LocalBranch, Place, RemoteBranch, TagInfo, WorktreeInfo } from './api';
import { m, type LangChoice } from './i18n.svelte';
import type { Theme } from './settings';

/** What a context menu entry does when chosen. */
export type MenuAction =
  | { kind: 'switch-local'; name: string }
  | { kind: 'switch-remote'; name: string }
  | { kind: 'switch-tag'; name: string }
  | { kind: 'open-worktree'; path: string }
  | { kind: 'jump'; row: number }
  | { kind: 'copy'; text: string }
  | { kind: 'theme'; theme: Theme }
  | { kind: 'lang'; lang: LangChoice }
  | { kind: 'updates-on-start'; on: boolean }
  | { kind: 'updates-now' };

export interface MenuItem {
  label: string;
  action: MenuAction;
  disabled?: boolean;
  /** An option of a group, such as the chosen theme: marked with ✓ when true. */
  checked?: boolean;
  /** With `checked`: it is turned on and off by itself, instead of being one of several. */
  toggle?: boolean;
  /** Draws a line above the entry, to group related entries. */
  separator?: boolean;
  /** Starts a group with this name, shown above it and read out by screen readers (Tema, Idioma). */
  group?: string;
}

/**
 * What a double click on a local branch does: switch to it, or open the worktree where it is checked
 * out (git does not allow one branch in two worktrees). Nothing for the current branch.
 */
export function primaryLocal(b: LocalBranch): MenuAction | null {
  if (b.current) return null;
  if (b.worktree) return { kind: 'open-worktree', path: b.worktree };
  return { kind: 'switch-local', name: b.name };
}

const jumpItem = (place: Place | null): MenuItem => ({
  label: m().menu.jump,
  action: { kind: 'jump', row: place?.row ?? 0 },
  disabled: !place,
});

/** `busy`: a branch switch is running, so nothing else may start one. */
export function localMenu(b: LocalBranch, busy: boolean): MenuItem[] {
  const primary = primaryLocal(b);
  const first: MenuItem =
    primary?.kind === 'open-worktree'
      ? { label: m().menu.openBranchWorktree, action: primary, disabled: busy }
      : {
          label: b.current ? m().menu.current : m().menu.switchBranch,
          action: primary ?? { kind: 'switch-local', name: b.name },
          disabled: !primary || busy,
        };
  return [
    first,
    jumpItem(b.place),
    { label: m().menu.copyName, action: { kind: 'copy', text: b.name }, separator: true },
  ];
}

export function remoteMenu(b: RemoteBranch, busy: boolean): MenuItem[] {
  return [
    {
      label: b.hasLocal ? m().menu.switchToLocal(b.short) : m().menu.createLocal(b.short),
      action: { kind: 'switch-remote', name: b.name },
      disabled: busy,
    },
    jumpItem(b.place),
    { label: m().menu.copyName, action: { kind: 'copy', text: b.name }, separator: true },
  ];
}

export function worktreeMenu(w: WorktreeInfo, busy: boolean): MenuItem[] {
  const items: MenuItem[] = [
    {
      label: w.current ? m().menu.worktreeOpen : m().menu.openWorktree,
      action: { kind: 'open-worktree', path: w.path },
      disabled: w.current || busy,
    },
    jumpItem(w.place),
    { label: m().menu.copyPath, action: { kind: 'copy', text: w.path }, separator: true },
  ];
  if (w.branch) items.push({ label: m().menu.copyBranch, action: { kind: 'copy', text: w.branch } });
  return items;
}

/** What a double click on a tag does: detach `HEAD` at it (ADR 0012). Nothing when `HEAD` is already there. */
export function primaryTag(t: TagInfo): MenuAction | null {
  return t.current ? null : { kind: 'switch-tag', name: t.name };
}

export function tagMenu(t: TagInfo, busy: boolean): MenuItem[] {
  const primary = primaryTag(t);
  return [
    {
      label: primary ? m().menu.switchTag : m().menu.headOnTag,
      action: primary ?? { kind: 'switch-tag', name: t.name },
      disabled: !primary || busy,
    },
    jumpItem(t.place),
    { label: m().menu.copyName, action: { kind: 'copy', text: t.name }, separator: true },
  ];
}

/**
 * The next enabled entry from `from` in direction `step` (1 or -1), wrapping around; `from` may be -1
 * or `items.length` to start at an end. -1 when every entry is disabled.
 */
export function nextEnabled(items: MenuItem[], from: number, step: 1 | -1): number {
  const n = items.length;
  for (let k = 1; k <= n; k++) {
    const i = (((from + k * step) % n) + n) % n;
    if (!items[i].disabled) return i;
  }
  return -1;
}

/**
 * Top-left corner for a menu of `width` × `height` opened at (`x`, `y`): it opens to the right and
 * downwards, and flips to the left or upwards when it would leave the window.
 */
export function placeMenu(
  x: number,
  y: number,
  width: number,
  height: number,
  viewportWidth: number,
  viewportHeight: number,
  margin = 4,
): { x: number; y: number } {
  const left = x + width + margin > viewportWidth ? x - width : x;
  const top = y + height + margin > viewportHeight ? y - height : y;
  return {
    x: Math.max(margin, Math.min(left, viewportWidth - width - margin)),
    y: Math.max(margin, Math.min(top, viewportHeight - height - margin)),
  };
}
