import { SvelteMap } from 'svelte/reactivity';
import { getRows, type Row } from './api';
import { ROW_H } from './graph';

const CHUNK = 256;

/**
 * Lazily fetches the rows of a tab from the backend in fixed-size chunks. One store per reading of its repository,
 * so late responses for a previous reading can never leak into the current one.
 */
export class RowStore {
  readonly tab: number;
  readonly total: number;
  /** Reactive: reading a row re-renders the reader when its chunk arrives. */
  #chunks = new SvelteMap<number, Row[]>();
  /** Chunks being fetched. Only used to avoid duplicate requests and to wait for them, so it is not reactive. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  #pending = new Map<number, Promise<void>>();

  constructor(tab: number, total: number) {
    this.tab = tab;
    this.total = total;
  }

  get(index: number): Row | undefined {
    return this.#chunks.get(Math.floor(index / CHUNK))?.[index % CHUNK];
  }

  /** Makes sure rows in `[from, to)` are loaded or being loaded. */
  ensure(from: number, to: number) {
    for (const c of this.#chunksOf(from, to)) {
      if (this.#chunks.has(c) || this.#pending.has(c)) continue;
      const fetch = getRows(this.tab, c * CHUNK, CHUNK)
        .then((rows) => void this.#chunks.set(c, rows))
        .catch((e) => console.error('get_rows failed', e))
        .finally(() => this.#pending.delete(c));
      this.#pending.set(c, fetch);
    }
  }

  /** Loads rows in `[from, to)` and waits for them: a reload swaps in a store once what is in view is there. */
  async preload(from: number, to: number) {
    this.ensure(from, to);
    await Promise.all(this.#chunksOf(from, to).map((c) => this.#pending.get(c)));
  }

  #chunksOf(from: number, to: number): number[] {
    const last = Math.min(to, this.total) - 1;
    const out = [];
    for (let c = Math.floor(Math.max(0, from) / CHUNK); c <= Math.floor(last / CHUNK); c++) out.push(c);
    return out;
  }
}

/**
 * Where to scroll after a reload so the list does not jump (spec 0016): the commit that was at the top of the view,
 * on row `topRow`, stays there now that it is on `newTopRow`. At the very top the view stays at the top, where new
 * commits show up; with that commit gone, it stays where it was.
 */
export function keptScroll(scrollTop: number, topRow: number, newTopRow: number | null): number {
  if (scrollTop === 0 || newTopRow === null) return scrollTop;
  return Math.max(0, scrollTop + (newTopRow - topRow) * ROW_H);
}
