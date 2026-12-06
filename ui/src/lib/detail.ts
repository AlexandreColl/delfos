import type { Signature } from './api';

const recorded = new Intl.DateTimeFormat('es-ES', { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' });

/** `+02:00`, `-05:30`: the time zone offset as git records it, in seconds. */
export function formatOffset(offset: number): string {
  const sign = offset < 0 ? '-' : '+';
  const minutes = Math.floor(Math.abs(offset) / 60);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${sign}${pad(Math.floor(minutes / 60))}:${pad(minutes % 60)}`;
}

/**
 * The date in the time zone it was recorded in, as `git log` shows it, not in the viewer's: a commit
 * made at 10:00 in Madrid reads 10:00 everywhere.
 */
export function recordedTime(s: Pick<Signature, 'time' | 'offset'>): string {
  return `${recorded.format(new Date((s.time + s.offset) * 1000))} (${formatOffset(s.offset)})`;
}

/**
 * Whether the committer is worth showing: someone else committed it, or it was committed at another
 * time (a rebase, a cherry-pick, an amend).
 */
export function showCommitter(author: Signature, committer: Signature): boolean {
  return (
    author.name !== committer.name ||
    author.email !== committer.email ||
    author.time !== committer.time ||
    author.offset !== committer.offset
  );
}

/** Lines that start a line of their own: indented code, list items, quotes and trailers (`Signed-off-by: …`). */
const OWN_LINE = /^(\s|[-*+•>]\s|\d+[.)]\s|[A-Za-z][\w-]*:\s)/;

/**
 * Joins the lines git messages are wrapped at (around 72 columns) back into paragraphs, so they flow
 * in the width of the panel. Blank lines, lists, indented code and trailers keep their line breaks.
 */
export function reflow(body: string): string {
  const lines = body.split(/\r?\n/);
  let out = lines[0] ?? '';
  for (let i = 1; i < lines.length; i++) {
    const line = lines[i];
    const prev = lines[i - 1];
    const join = line.trim() !== '' && prev.trim() !== '' && !OWN_LINE.test(line);
    out += join ? ` ${line.trimStart()}` : `\n${line}`;
  }
  return out;
}
