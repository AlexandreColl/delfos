import { describe, expect, it } from 'vitest';
import { addTab, closeTab, openIn, openPath, savedTabs, startTabs, tabFrom, type Tabs } from './tabs';

const A = 'C:\\work\\api';
const B = 'C:\\work\\web';
const C = 'D:\\docs';

/** Tabs with these repositories (`null`: an empty one), and the one at `chosen` on screen. */
function tabsOf(paths: (string | null)[], chosen: number): Tabs {
  const tabs = paths.reduce((t, p) => addTab(t, p), { list: [], chosen: 0 } as Tabs);
  return { ...tabs, chosen: tabs.list[chosen].id };
}

const paths = (tabs: Tabs) => tabs.list.map((t) => t.path);
const chosen = (tabs: Tabs) => tabs.list.findIndex((t) => t.id === tabs.chosen);

describe('opening', () => {
  it('adds an empty tab on the right of all and goes to it', () => {
    const tabs = addTab(tabsOf([A, B], 0));
    expect(paths(tabs)).toEqual([A, B, null]);
    expect(chosen(tabs)).toBe(2);
  });

  it('opens a repository in the empty tab', () => {
    const before = tabsOf([A, null, B], 1);
    const tabs = openIn(before, before.chosen, C);
    expect(paths(tabs)).toEqual([A, C, B]);
    expect(chosen(tabs)).toBe(1);
    expect(tabs.list[1].id).toBe(before.list[1].id);
    // The others are the same objects: their views have nothing new to read.
    expect(tabs.list[0]).toBe(before.list[0]);
    expect(tabs.list[2]).toBe(before.list[2]);
  });

  it('goes to the tab that already has the repository', () => {
    const before = tabsOf([A, B, null], 2);
    const tabs = openIn(before, before.chosen, 'c:/WORK/api/');
    expect(paths(tabs)).toEqual([A, B]);
    expect(chosen(tabs)).toBe(0);
    expect(tabs.list[0]).toBe(before.list[0]);
  });

  it('tries the repository of a tab again when it is picked in the same tab', () => {
    const before = tabsOf([A], 0);
    const tabs = openIn(before, before.chosen, A);
    expect(paths(tabs)).toEqual([A]);
    expect(tabs.list[0].id).toBe(before.list[0].id);
    expect(tabs.list[0]).not.toBe(before.list[0]);
  });

  it('opens a worktree in a new tab', () => {
    const before = tabsOf([A, B], 0);
    const tabs = openPath(before, C, true);
    expect(paths(tabs)).toEqual([A, B, C]);
    expect(chosen(tabs)).toBe(2);
    expect(tabs.list[2].worktree).toBe(true);
    // Its own tab, when it has one.
    const again = openPath({ ...tabs, chosen: tabs.list[0].id }, C, true);
    expect(again.list).toBe(tabs.list);
    expect(chosen(again)).toBe(2);
  });
});

describe('closeTab', () => {
  const closeAt = (tabs: Tabs, i: number) => closeTab(tabs, tabs.list[i].id);

  it('closing the chosen tab goes to the one on its right, or on its left', () => {
    const middle = closeAt(tabsOf([A, B, C], 1), 1);
    expect(paths(middle)).toEqual([A, C]);
    expect(chosen(middle)).toBe(1);
    const last = closeAt(tabsOf([A, B, C], 2), 2);
    expect(paths(last)).toEqual([A, B]);
    expect(chosen(last)).toBe(1);
  });

  it('closing another tab keeps the chosen one', () => {
    const tabs = closeAt(tabsOf([A, B, C], 2), 0);
    expect(paths(tabs)).toEqual([B, C]);
    expect(chosen(tabs)).toBe(1);
  });

  it('closing the last one leaves an empty tab', () => {
    const before = tabsOf([A], 0);
    const tabs = closeAt(before, 0);
    expect(paths(tabs)).toEqual([null]);
    expect(chosen(tabs)).toBe(0);
    // Never the id of a closed one: an answer still on its way would end in the new tab.
    expect(tabs.chosen).not.toBe(before.chosen);
  });
});

describe('tabFrom', () => {
  it('goes to the next and the previous tab, around the ends', () => {
    const tabs = tabsOf([A, B, C], 0);
    const [a, b, c] = tabs.list.map((t) => t.id);
    expect(tabFrom(tabs, a, 1)).toBe(b);
    expect(tabFrom(tabs, c, 1)).toBe(a);
    expect(tabFrom(tabs, a, -1)).toBe(c);
    const one = tabsOf([A], 0);
    expect(tabFrom(one, one.chosen, 1)).toBe(one.chosen);
  });
});

describe('startTabs', () => {
  const start = (saved: string | null, last: string | null = null, path: string | null = null) => {
    const tabs = startTabs(saved, last, path);
    return { paths: paths(tabs), chosen: chosen(tabs) };
  };

  it('brings back the tabs in order, with the same one chosen and without the empty ones', () => {
    expect(start(savedTabs(tabsOf([A, null, B, C], 2)))).toEqual({ paths: [A, B, C], chosen: 1 });
    // With an empty one on screen, the one on its right, or the last one.
    expect(start(savedTabs(tabsOf([A, null, B], 1)))).toEqual({ paths: [A, B], chosen: 1 });
    expect(start(savedTabs(tabsOf([A, B, null], 2)))).toEqual({ paths: [A, B], chosen: 1 });
    expect(start(savedTabs(tabsOf([null], 0)))).toEqual({ paths: [null], chosen: 0 });
  });

  it('reads the remembered tabs and ignores what is not a list of paths', () => {
    expect(start(JSON.stringify({ paths: [A, 3, '', null, B], chosen: 1 }))).toEqual({ paths: [A, B], chosen: 1 });
    expect(start(JSON.stringify({ paths: [A, B], chosen: 9 }))).toEqual({ paths: [A, B], chosen: 0 });
    for (const raw of ['not json', '3', '[]', '{"paths":"C:"}']) {
      expect(start(raw)).toEqual({ paths: [null], chosen: 0 });
    }
  });

  it('opens the last repository when there are no remembered tabs', () => {
    expect(start(null, A)).toEqual({ paths: [A], chosen: 0 });
    expect(start(null, A, B)).toEqual({ paths: [B], chosen: 0 });
    // Every tab was closed: the last one does not come back.
    expect(start(savedTabs(tabsOf([null], 0)), A)).toEqual({ paths: [null], chosen: 0 });
  });

  it('puts the path of the command line in front', () => {
    const saved = savedTabs(tabsOf([A, B], 1));
    expect(start(saved, null, C)).toEqual({ paths: [A, B, C], chosen: 2 });
    expect(start(saved, null, 'c:/work/api')).toEqual({ paths: [A, B], chosen: 0 });
  });
});
