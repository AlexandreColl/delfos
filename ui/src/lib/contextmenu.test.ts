import { describe, expect, it } from 'vitest';
import type { LocalBranch, TagInfo } from './api';
import {
  localMenu,
  nextEnabled,
  placeMenu,
  primaryLocal,
  primaryTag,
  remoteMenu,
  tagMenu,
  worktreeMenu,
  type MenuItem,
} from './contextmenu';

const local = (name: string, extra: Partial<LocalBranch> = {}): LocalBranch => ({
  name,
  folder: null,
  short: name,
  flow: null,
  current: false,
  upstream: null,
  worktree: null,
  place: { row: 7, color: 0 },
  ...extra,
});

const summary = (items: MenuItem[]) => items.map((i) => `${i.label}${i.disabled ? ' (off)' : ''}`);

describe('primaryLocal', () => {
  it('switches, opens the worktree that has the branch, or does nothing for the current one', () => {
    expect(primaryLocal(local('feature/a'))).toEqual({ kind: 'switch-local', name: 'feature/a' });
    expect(primaryLocal(local('ui', { worktree: 'C:\\repo-ui' }))).toEqual({
      kind: 'open-worktree',
      path: 'C:\\repo-ui',
    });
    expect(primaryLocal(local('main', { current: true }))).toBeNull();
  });
});

describe('localMenu', () => {
  it('offers switching, jumping and copying the full name', () => {
    const items = localMenu(local('feature/a', { folder: 'feature', short: 'a' }), false);
    expect(summary(items)).toEqual(['Cambiar a esta rama', 'Ir al commit', 'Copiar nombre']);
    expect(items[1].action).toEqual({ kind: 'jump', row: 7 });
    expect(items[2]).toMatchObject({ action: { kind: 'copy', text: 'feature/a' }, separator: true });
  });

  it('cannot switch to the current branch, nor while another switch runs', () => {
    expect(summary(localMenu(local('main', { current: true }), false))[0]).toBe('Rama actual (off)');
    expect(localMenu(local('dev'), true)[0].disabled).toBe(true);
  });

  it('opens the worktree for a branch checked out elsewhere', () => {
    expect(localMenu(local('ui', { worktree: 'C:\\repo-ui' }), false)[0]).toMatchObject({
      label: 'Abrir el worktree de esta rama',
      action: { kind: 'open-worktree', path: 'C:\\repo-ui' },
    });
  });

  it('cannot jump when the commit is not in the graph', () => {
    expect(localMenu(local('x', { place: null }), false)[1].disabled).toBe(true);
  });
});

describe('remoteMenu', () => {
  const remote = (hasLocal: boolean) => ({ name: 'origin/feature/a', short: 'feature/a', hasLocal, place: null });
  it('says whether it switches to the local branch or creates it', () => {
    expect(remoteMenu(remote(true), false)[0].label).toBe('Cambiar a la rama local feature/a');
    expect(remoteMenu(remote(false), false)[0].label).toBe('Crear la rama local feature/a y cambiar a ella');
    expect(remoteMenu(remote(false), false)[2].action).toEqual({ kind: 'copy', text: 'origin/feature/a' });
  });
});

describe('worktreeMenu', () => {
  const wt = { path: 'C:\\repo-ui', name: 'repo-ui', branch: 'ui', current: false, main: false, place: null };
  it('opens it and copies its path and its branch', () => {
    expect(summary(worktreeMenu(wt, false))).toEqual([
      'Abrir este worktree',
      'Ir al commit (off)',
      'Copiar ruta',
      'Copiar nombre de la rama',
    ]);
  });
  it('cannot reopen the current one and has no branch to copy when detached', () => {
    expect(summary(worktreeMenu({ ...wt, current: true, branch: null }, false))).toEqual([
      'Worktree abierto (off)',
      'Ir al commit (off)',
      'Copiar ruta',
    ]);
  });
});

describe('tagMenu', () => {
  const tag = (current: boolean): TagInfo => ({
    name: 'v1.0.0',
    annotated: true,
    message: null,
    current,
    place: { row: 3, color: 1 },
  });

  it('checks out the tag with a detached HEAD, jumps and copies', () => {
    const items = tagMenu(tag(false), false);
    expect(summary(items)).toEqual(['Cambiar a este tag (HEAD desacoplado)', 'Ir al commit', 'Copiar nombre']);
    expect(items[0].action).toEqual({ kind: 'switch-tag', name: 'v1.0.0' });
    expect(items[1].action).toEqual({ kind: 'jump', row: 3 });
  });

  it('cannot check out the tag HEAD is at, nor while another switch runs', () => {
    expect(summary(tagMenu(tag(true), false))[0]).toBe('HEAD está en este tag (off)');
    expect(tagMenu(tag(false), true)[0].disabled).toBe(true);
  });
});

describe('primaryTag', () => {
  it('detaches HEAD at the tag, or does nothing when it is already there', () => {
    expect(primaryTag({ name: 'v1', annotated: false, message: null, current: false, place: null })).toEqual({
      kind: 'switch-tag',
      name: 'v1',
    });
    expect(primaryTag({ name: 'v1', annotated: false, message: null, current: true, place: null })).toBeNull();
  });
});

describe('nextEnabled', () => {
  // Entries 0 and 2 are disabled.
  const items: MenuItem[] = [true, false, true, false].map((disabled, i) => ({
    label: String(i),
    action: { kind: 'jump', row: i },
    disabled,
  }));

  it('skips disabled entries and wraps around', () => {
    expect(nextEnabled(items, -1, 1)).toBe(1);
    expect(nextEnabled(items, 1, 1)).toBe(3);
    expect(nextEnabled(items, 3, 1)).toBe(1);
    expect(nextEnabled(items, 1, -1)).toBe(3);
    expect(nextEnabled(items, items.length, -1)).toBe(3);
  });

  it('returns -1 when nothing is enabled', () => {
    expect(nextEnabled([{ label: 'x', action: { kind: 'jump', row: 0 }, disabled: true }], -1, 1)).toBe(-1);
  });
});

describe('placeMenu', () => {
  it('opens at the pointer when it fits', () => {
    expect(placeMenu(100, 100, 200, 120, 1280, 800)).toEqual({ x: 100, y: 100 });
  });
  it('flips left and up near the right and bottom edges', () => {
    expect(placeMenu(1200, 750, 200, 120, 1280, 800)).toEqual({ x: 1000, y: 630 });
  });
  it('stays inside a window smaller than the menu would need', () => {
    expect(placeMenu(50, 50, 200, 120, 180, 100)).toEqual({ x: 4, y: 4 });
  });
});
