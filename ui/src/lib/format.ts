const rtf = new Intl.RelativeTimeFormat('es', { numeric: 'auto' });
const abs = new Intl.DateTimeFormat('es-ES', { dateStyle: 'medium', timeStyle: 'short' });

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
    if (Math.abs(diff) >= size) return rtf.format(Math.round(diff / size), unit);
  }
  return 'ahora';
}

export const absoluteTime = (seconds: number) => abs.format(new Date(seconds * 1000));

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return '?';
  const letters = parts.length === 1 ? parts[0].slice(0, 2) : parts[0][0] + parts[parts.length - 1][0];
  return letters.toUpperCase();
}

/** What the notice says after copying: the first line, cut at `max` characters, with `…` when there is more. */
export function copiedNotice(text: string, max = 80): string {
  const first = text.split(/\r?\n/)[0];
  const cut = first.length > max ? `${first.slice(0, max).trimEnd()}…` : first;
  return `Copiado: ${cut}${cut === first && first !== text.trimEnd() ? '…' : ''}`;
}
