import type { Search } from './api';
import { m } from './i18n.svelte';
import { formatCount } from './detail';

/**
 * The search itself runs in the core (ADR 0014). This module marks what it found in the visible rows, with the same
 * rule: the query without the spaces around it, ignoring case, inside the message or the author, or at the start of
 * the SHA from `MIN_SHA_PREFIX` hexadecimal digits.
 */

/** As `MIN_SHA_PREFIX` in `crates/delfos-core/src/search.rs`. */
export const MIN_SHA_PREFIX = 4;

export interface Part {
  text: string;
  mark: boolean;
}

/** The query as the core compares it: without the spaces around it, in lowercase. */
export const needle = (query: string) => query.trim().toLowerCase();

/** `text` cut into the pieces that are `needle`, ignoring case, and the rest. */
export function marks(text: string, needle: string): Part[] {
  const lower = text.toLowerCase();
  // A few characters change length in lowercase (`İ` becomes two): the positions would no longer line up with the
  // text, so it is better to mark nothing than the wrong letters.
  if (!needle || lower.length !== text.length) return [{ text, mark: false }];
  const parts: Part[] = [];
  let from = 0;
  for (let at = lower.indexOf(needle); at !== -1; at = lower.indexOf(needle, from)) {
    if (at > from) parts.push({ text: text.slice(from, at), mark: false });
    from = at + needle.length;
    parts.push({ text: text.slice(at, from), mark: true });
  }
  if (from < text.length || parts.length === 0) parts.push({ text: text.slice(from), mark: false });
  return parts;
}

/** How many characters at the start of the SHA `id` the query matches as an abbreviated SHA; 0 when it does not. */
export function shaMark(id: string, needle: string): number {
  const sha = needle.length >= MIN_SHA_PREFIX && needle.length <= 40 && /^[0-9a-f]+$/.test(needle);
  return sha && id.startsWith(needle) ? needle.length : 0;
}

/**
 * The row a step to the next result starts from: the one after the selected row going down, the one before going up,
 * around the ends. Without a selection, from the first row going down and from the last one going up.
 */
export function stepStart(selected: number | null, rows: number, forward: boolean): number {
  if (selected === null) return forward ? 0 : rows - 1;
  return forward ? (selected + 1) % rows : (selected - 1 + rows) % rows;
}

/** `3 de 120` on a result; `120 resultados` once the selection moves elsewhere; `Sin resultados`. */
export function counter(search: Search, selected: number | null): string {
  const t = m().search;
  if (search.total === 0) return t.none;
  if (search.hit && search.hit.row === selected)
    return t.at(formatCount(search.hit.index + 1), formatCount(search.total));
  return t.results(search.total, formatCount(search.total));
}
