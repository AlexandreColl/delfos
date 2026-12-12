import { describe, expect, it } from 'vitest';
import { MAX_RECENT, addRecent, parseRecent, recentMenu, removeRecent, samePath, splitRepoPath } from './recent';

describe('addRecent', () => {
  it('puts the opened repository first without repeating it', () => {
    expect(addRecent([], 'C:\\a')).toEqual(['C:\\a']);
    expect(addRecent(['C:\\a', 'C:\\b', 'C:\\c'], 'C:\\b')).toEqual(['C:\\b', 'C:\\a', 'C:\\c']);
  });

  it('keeps the 10 latest', () => {
    const full = Array.from({ length: MAX_RECENT }, (_, i) => `C:\\repo${i}`);
    const list = addRecent(full, 'C:\\new');
    expect(list).toHaveLength(MAX_RECENT);
    expect(list[0]).toBe('C:\\new');
    expect(list).not.toContain(`C:\\repo${MAX_RECENT - 1}`);
  });

  it('treats paths that differ in case, slashes or a trailing slash as the same', () => {
    expect(samePath('C:\\Users\\Ana\\Repo', 'c:/users/ana/repo/')).toBe(true);
    expect(samePath('C:\\repo', 'C:\\repo2')).toBe(false);
    // The path of this time replaces the old spelling.
    expect(addRecent(['c:/work/delfos/', 'C:\\b'], 'C:\\Work\\Delfos')).toEqual(['C:\\Work\\Delfos', 'C:\\b']);
  });
});

describe('removeRecent', () => {
  it('removes a repository', () => {
    expect(removeRecent(['C:\\a', 'C:\\b'], 'c:/A')).toEqual(['C:\\b']);
    expect(removeRecent(['C:\\a'], 'C:\\z')).toEqual(['C:\\a']);
  });
});

describe('parseRecent', () => {
  it('reads the remembered list and ignores what is not a list of paths', () => {
    expect(parseRecent('["C:\\\\a","C:\\\\b"]')).toEqual(['C:\\a', 'C:\\b']);
    expect(parseRecent('["C:\\\\a",3,"",null]')).toEqual(['C:\\a']);
    expect(parseRecent(null)).toEqual([]);
    expect(parseRecent('{"a":1}')).toEqual([]);
    expect(parseRecent('not json')).toEqual([]);
  });
});

describe('splitRepoPath', () => {
  it('splits the name from its folder, keeping the slash of a root', () => {
    expect(splitRepoPath('C:\\Users\\ana\\delfos')).toEqual({ name: 'delfos', folder: 'C:\\Users\\ana' });
    expect(splitRepoPath('C:\\Users\\ana\\delfos\\')).toEqual({ name: 'delfos', folder: 'C:\\Users\\ana' });
    expect(splitRepoPath('D:\\repo')).toEqual({ name: 'repo', folder: 'D:\\' });
    expect(splitRepoPath('/home/ana/repo')).toEqual({ name: 'repo', folder: '/home/ana' });
    expect(splitRepoPath('/repo')).toEqual({ name: 'repo', folder: '/' });
    expect(splitRepoPath('repo')).toEqual({ name: 'repo', folder: '' });
  });
});

describe('recentMenu', () => {
  it('lists the other repositories, newest first, with their folder', () => {
    const list = ['C:\\work\\delfos', 'C:\\work\\api', 'D:\\web'];
    expect(recentMenu(list, 'c:/work/delfos')).toEqual([
      { label: 'api', detail: 'C:\\work', action: { kind: 'open-repo', path: 'C:\\work\\api' } },
      { label: 'web', detail: 'D:\\', action: { kind: 'open-repo', path: 'D:\\web' } },
    ]);
    expect(recentMenu(list, null)).toHaveLength(3);
    expect(recentMenu(['C:\\work\\delfos'], 'C:\\work\\delfos')).toEqual([]);
  });
});
