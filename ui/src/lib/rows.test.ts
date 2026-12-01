import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Row } from './api';

const getRows = vi.fn();
vi.mock('./api', () => ({ getRows: (start: number, count: number) => getRows(start, count) }));

const { RowStore } = await import('./rows.svelte');

const fakeRows = (start: number, count: number) =>
  Array.from({ length: count }, (_, i) => ({ id: String(start + i) }) as Row);

describe('RowStore', () => {
  beforeEach(() => {
    getRows.mockReset();
    getRows.mockImplementation(async (start: number, count: number) => fakeRows(start, count));
  });

  it('fetches only the chunks covering the requested range', async () => {
    const store = new RowStore(1000);
    store.ensure(250, 300);
    expect(getRows.mock.calls).toEqual([
      [0, 256],
      [256, 256],
    ]);
    await vi.waitFor(() => expect(store.get(299)).toBeDefined());
    expect(store.get(299)?.id).toBe('299');
  });

  it('does not fetch a chunk twice, even while it is in flight', async () => {
    const store = new RowStore(1000);
    store.ensure(0, 10);
    store.ensure(5, 20);
    await vi.waitFor(() => expect(store.get(0)).toBeDefined());
    store.ensure(0, 10);
    expect(getRows).toHaveBeenCalledTimes(1);
  });

  it('never asks past the last row', () => {
    const store = new RowStore(100);
    store.ensure(50, 5000);
    expect(getRows.mock.calls).toEqual([[0, 256]]);
  });

  it('returns undefined for rows not loaded yet', () => {
    const store = new RowStore(1000);
    expect(store.get(10)).toBeUndefined();
  });
});
