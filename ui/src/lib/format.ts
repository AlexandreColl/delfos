import { fmt, m } from './i18n.svelte';

const UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 365 * 24 * 3600],
  ['month', 30 * 24 * 3600],
  ['week', 7 * 24 * 3600],
  ['day', 24 * 3600],
  ['hour', 3600],
  ['minute', 60],
];

export function relativeTime(seconds: number): string {
  const diff = seconds - Date.now() / 1000;
  for (const [unit, size] of UNITS) {
    if (Math.abs(diff) >= size) return fmt().relative.format(Math.round(diff / size), unit);
  }
  return m().graph.now;
}

export const absoluteTime = (seconds: number) => fmt().date.format(new Date(seconds * 1000));

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return '?';
  const letters = parts.length === 1 ? parts[0].slice(0, 2) : parts[0][0] + parts[parts.length - 1][0];
  return letters.toUpperCase();
}

/** What git calls a stash in the terminal. */
export const stashName = (stash: number) => `stash@{${stash}}`;

/** What the notice says after copying: the first line, cut at `max` characters, with `…` when there is more. */
export function copiedNotice(text: string, max = 80): string {
  const first = text.split(/\r?\n/)[0];
  const cut = first.length > max ? `${first.slice(0, max).trimEnd()}…` : first;
  return m().app.copied(`${cut}${cut === first && first !== text.trimEnd() ? '…' : ''}`);
}
