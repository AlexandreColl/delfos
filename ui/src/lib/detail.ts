import type { ChangeKind, ChangedFile, Changes, Signature } from './api';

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

/** The start of a list item (`- `, `* `, `1. `…), nested ones included. */
const LIST_ITEM = /^\s*([-*+•]|\d+[.)])\s/;

/**
 * Joins the lines git messages are wrapped at (around 72 columns) back into paragraphs, so they flow
 * in the width of the panel. Blank lines, lists, indented code and trailers keep their line breaks; the
 * indented lines right after a list item carry on with its text, as they do when a list item is wrapped.
 */
export function reflow(body: string): string {
  const lines = body.split(/\r?\n/);
  let out = lines[0] ?? '';
  let inItem = LIST_ITEM.test(out);
  for (let i = 1; i < lines.length; i++) {
    const line = lines[i];
    const prev = lines[i - 1];
    const item = LIST_ITEM.test(line);
    const carriesOn = inItem && !item && /^\s/.test(line);
    const join = line.trim() !== '' && prev.trim() !== '' && (carriesOn || !OWN_LINE.test(line));
    out += join ? ` ${line.trimStart()}` : `\n${line}`;
    inItem = item || (inItem && join);
  }
  return out;
}

/** The letter `git status --short` shows for each kind of change, and its name. */
export const CHANGE: Record<ChangeKind, { letter: string; label: string }> = {
  added: { letter: 'A', label: 'Añadido' },
  modified: { letter: 'M', label: 'Modificado' },
  deleted: { letter: 'D', label: 'Borrado' },
  renamed: { letter: 'R', label: 'Renombrado' },
  copied: { letter: 'C', label: 'Copiado' },
};

const count = new Intl.NumberFormat('es-ES');

/** `12.345`: thousands separated as in the rest of the Spanish text. */
export const formatCount = (n: number) => count.format(n);

/** `ui/src/App.svelte` is `App.svelte` in `ui/src`; a file at the root has no folder. */
export function splitPath(path: string): { name: string; dir: string } {
  const slash = path.lastIndexOf('/');
  return slash < 0 ? { name: path, dir: '' } : { name: path.slice(slash + 1), dir: path.slice(0, slash) };
}

/** The tooltip of a changed file: `Renombrado: old.txt → docs/new.txt`. */
export function changeTitle(f: ChangedFile): string {
  const label = CHANGE[f.kind].label;
  return f.from ? `${label}: ${f.from} → ${f.path}` : `${label}: ${f.path}`;
}

/** `Y 5 ficheros más` when the core sent only the first files of a huge commit; empty when it sent them all. */
export function moreFiles(c: Changes): string {
  const more = c.total - c.files.length;
  if (more <= 0) return '';
  return `Y ${formatCount(more)} ${more === 1 ? 'fichero' : 'ficheros'} más`;
}
