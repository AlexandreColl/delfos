import { SvelteMap } from 'svelte/reactivity';
import { getRows, type Row } from './api';

const CHUNK = 256;

/**
 * Lazily fetches rows from the backend in fixed-size chunks. One store per opened repository,
 * so late responses for a previous repository can never leak into the current one.
 */
export class RowStore {
  readonly total: number;
  /** Reactive: reading a row re-renders the reader when its chunk arrives. */
  #chunks = new SvelteMap<number, Row[]>();
  /** Chunks being fetched. Only used to avoid duplicate requests, so it is not reactive. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  #pending = new Set<number>();

  constructor(total: number) {
    this.total = total;
  }

  get(index: number): Row | undefined {
    return this.#chunks.get(Math.floor(index / CHUNK))?.[index % CHUNK];
  }

  /** Makes sure rows in `[from, to)` are loaded or being loaded. */
  ensure(from: number, to: number) {
    const last = Math.min(to, this.total) - 1;
    for (let c = Math.floor(from / CHUNK); c <= Math.floor(last / CHUNK); c++) {
      if (this.#chunks.has(c) || this.#pending.has(c)) continue;
      this.#pending.add(c);
      getRows(c * CHUNK, CHUNK)
        .then((rows) => this.#chunks.set(c, rows))
        .catch((e) => console.error('get_rows failed', e))
        .finally(() => this.#pending.delete(c));
    }
  }
}
