import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Row } from './api';

const getRows = vi.fn();
vi.mock('./api', () => ({ getRows: (tab: number, start: number, count: number) => getRows(tab, start, count) }));

const { RowStore, keptScroll } = await import('./rows.svelte');
const { ROW_H } = await import('./graph');

const fakeRows = (start: number, count: number) =>
  Array.from({ length: count }, (_, i) => ({ id: String(start + i) }) as Row);

describe('RowStore', () => {
  beforeEach(() => {
    getRows.mockReset();
    getRows.mockImplementation(async (_tab: number, start: number, count: number) => fakeRows(start, count));
  });

  it('fetches only the chunks covering the requested range', async () => {
    const store = new RowStore(7, 1000);
    store.ensure(250, 300);
    expect(getRows.mock.calls).toEqual([
      [7, 0, 256],
      [7, 256, 256],
    ]);
    await vi.waitFor(() => expect(store.get(299)).toBeDefined());
    expect(store.get(299)?.id).toBe('299');
  });

  it('does not fetch a chunk twice, even while it is in flight', async () => {
    const store = new RowStore(7, 1000);
    store.ensure(0, 10);
    store.ensure(5, 20);
    await vi.waitFor(() => expect(store.get(0)).toBeDefined());
    store.ensure(0, 10);
    expect(getRows).toHaveBeenCalledTimes(1);
  });

  it('never asks past the last row', () => {
    const store = new RowStore(7, 100);
    store.ensure(50, 5000);
    expect(getRows.mock.calls).toEqual([[7, 0, 256]]);
  });

  it('returns undefined for rows not loaded yet', () => {
    const store = new RowStore(7, 1000);
    expect(store.get(10)).toBeUndefined();
  });
});

describe('RowStore.preload', () => {
  beforeEach(() => {
    getRows.mockReset();
    getRows.mockImplementation(async (_tab: number, start: number, count: number) => fakeRows(start, count));
  });

  it('waits until the rows are there', async () => {
    const store = new RowStore(7, 1000);
    await store.preload(-10, 300);
    expect(store.get(0)?.id).toBe('0');
    expect(store.get(299)?.id).toBe('299');
    expect(getRows).toHaveBeenCalledTimes(2);
  });
});

describe('keptScroll', () => {
  it('keeps the top commit in place, and the top of the list at the top', () => {
    // Three new commits above: the commit on row 10, 5 px under the top, is now on row 13.
    expect(keptScroll(10 * ROW_H + 5, 10, 13)).toBe(13 * ROW_H + 5);
    // Commits gone above it (a reset): it moves up as many rows.
    expect(keptScroll(10 * ROW_H, 10, 8)).toBe(8 * ROW_H);
    // At the very top, the new commits show up there.
    expect(keptScroll(0, 0, 3)).toBe(0);
    // The commit at the top is gone: the list stays where it was.
    expect(keptScroll(10 * ROW_H, 10, null)).toBe(10 * ROW_H);
  });
});
