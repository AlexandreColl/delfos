import { describe, expect, it } from 'vitest';
import type { Branches, LocalBranch } from './api';
import { aheadBehind, detachedTag, filterBranches, flatRemotes, flowLabel, groupLocal, remotePrefix } from './sidebar';

const local = (name: string, extra: Partial<LocalBranch> = {}): LocalBranch => {
  const slash = name.indexOf('/');
  return {
    name,
    folder: slash > 0 ? name.slice(0, slash) : null,
    short: slash > 0 ? name.slice(slash + 1) : name,
    flow: null,
    current: false,
    upstream: null,
    worktree: null,
    place: null,
    ...extra,
  };
};

const branches = (overrides: Partial<Branches> = {}): Branches => ({
  detached: null,
  local: [],
  remotes: [],
  worktrees: [],
  tags: [],
  flow: { source: 'none', main: null, develop: null },
  ...overrides,
});

describe('groupLocal', () => {
  it('keeps branches without folder and groups the rest by folder, in order', () => {
    const items = groupLocal([local('main'), local('develop'), local('feature/a'), local('feature/b'), local('fix/x')]);
    expect(items.map((i) => (i.type === 'branch' ? i.branch.name : `${i.name}/ (${i.branches.length})`))).toEqual([
      'main',
      'develop',
      'feature/ (2)',
      'fix/ (1)',
    ]);
  });
});

describe('filterBranches', () => {
  const all = branches({
    local: [local('main'), local('feature/login')],
    remotes: [
      {
        name: 'origin',
        branches: [
          { name: 'origin/main', short: 'main', hasLocal: true, place: null },
          { name: 'origin/feature/login', short: 'feature/login', hasLocal: true, place: null },
        ],
      },
      { name: 'fork', branches: [{ name: 'fork/main', short: 'main', hasLocal: false, place: null }] },
    ],
    worktrees: [{ path: 'C:\\w', name: 'w', branch: 'feature/login', current: false, main: false, place: null }],
    tags: [{ name: 'v1.0.0', annotated: true, message: null, current: false, place: null }],
  });

  it('matches names case-insensitively and drops empty remotes', () => {
    const f = filterBranches(all, 'LOGIN');
    expect(f.local.map((b) => b.name)).toEqual(['feature/login']);
    expect(f.remotes.map((g) => g.name)).toEqual(['origin']);
    expect(f.worktrees).toHaveLength(1);
    expect(f.tags).toHaveLength(0);
  });

  it('returns everything for an empty query', () => {
    expect(filterBranches(all, '  ')).toBe(all);
  });
});

describe('flatRemotes', () => {
  const group = (name: string) => ({
    name,
    branches: [{ name: `${name}/main`, short: 'main', hasLocal: false, place: null }],
  });

  it('lists the branches of a single remote without a folder', () => {
    expect(flatRemotes(branches({ remotes: [group('origin')] }))).toBe(true);
  });

  it('keeps a folder for each remote when there are several', () => {
    expect(flatRemotes(branches({ remotes: [group('origin'), group('upstream')] }))).toBe(false);
  });
});

describe('remotePrefix', () => {
  it('is the remote and its slash, also when either has slashes', () => {
    const remote = (name: string, short: string) => ({ name, short, hasLocal: false, place: null });
    expect(remotePrefix(remote('origin/main', 'main'))).toBe('origin/');
    expect(remotePrefix(remote('origin/feature/x', 'feature/x'))).toBe('origin/');
    expect(remotePrefix(remote('team/upstream/main', 'main'))).toBe('team/upstream/');
  });
});

describe('flowLabel', () => {
  const flow = (source: Branches['flow']['source']) => ({ source, main: 'main', develop: 'develop' });

  it('says gitflow whether it is configured or given away by the names, and the tooltip says which', () => {
    expect(flowLabel(flow('config'))).toEqual({ text: 'gitflow', title: 'Configurado con git flow init' });
    expect(flowLabel(flow('convention'))).toEqual({
      text: 'gitflow',
      title: 'Deducido de la rama develop: este clon no tiene la configuración de git flow init',
    });
  });

  it('is null when the repository does not use gitflow', () => {
    expect(flowLabel({ source: 'none', main: null, develop: null })).toBeNull();
  });
});

describe('aheadBehind', () => {
  const up = (ahead: number, behind: number, gone = false) => ({ name: 'origin/x', ahead, behind, gone });
  it('shows only the non-zero counts', () => {
    expect(aheadBehind(local('x', { upstream: up(2, 1) }))).toBe('↑2 ↓1');
    expect(aheadBehind(local('x', { upstream: up(0, 3) }))).toBe('↓3');
    expect(aheadBehind(local('x', { upstream: up(0, 0) }))).toBe('');
  });
  it('shows nothing without upstream or when it is gone', () => {
    expect(aheadBehind(local('x'))).toBe('');
    expect(aheadBehind(local('x', { upstream: up(1, 1, true) }))).toBe('');
  });
});

describe('detachedTag', () => {
  const tag = (name: string, current: boolean) => ({ name, annotated: false, message: null, current, place: null });
  it('names the newest tag HEAD is detached at', () => {
    const b = branches({ detached: 'abc', tags: [tag('v2', false), tag('v1.1', true), tag('v1', true)] });
    expect(detachedTag(b)).toBe('v1.1');
  });
  it('is null on a branch, or detached at a commit without tags', () => {
    expect(detachedTag(branches({ tags: [tag('v1', false)] }))).toBeNull();
    expect(detachedTag(branches({ detached: 'abc', tags: [tag('v1', false)] }))).toBeNull();
  });
});
