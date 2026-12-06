import type { DiffContent, Hunk, LineKind } from './api';

/** A row of the diff view: the header of a block of changes, or one of its lines. */
export type DiffRow =
  { type: 'hunk'; text: string } | { type: LineKind; old: number | null; new: number | null; text: string };

/** `@@ -12,7 +12,9 @@`, as git writes it: a block of a single line leaves out its length. */
export function hunkHeader(h: Hunk): string {
  const range = (start: number, lines: number) => (lines === 1 ? `${start}` : `${start},${lines}`);
  return `@@ -${range(h.oldStart, h.oldLines)} +${range(h.newStart, h.newLines)} @@`;
}

/** The rows the diff view draws, one per line: each block's header, then its lines. */
export function diffRows(hunks: Hunk[]): DiffRow[] {
  const rows: DiffRow[] = [];
  for (const h of hunks) {
    rows.push({ type: 'hunk', text: hunkHeader(h) });
    for (const l of h.lines) rows.push({ type: l.kind, old: l.old, new: l.new, text: l.text });
  }
  return rows;
}

/** Columns of the widest row, with tabs every `tab` columns as the view draws them: the width of the horizontal scroll. */
export function widestRow(rows: DiffRow[], tab = 4): number {
  let widest = 0;
  for (const row of rows) {
    let column = 0;
    for (const ch of row.text) column = ch === '\t' ? column + tab - (column % tab) : column + 1;
    widest = Math.max(widest, column);
  }
  return widest;
}

/** Digits of the biggest line number, to size the gutter. */
export function lineDigits(hunks: Hunk[]): number {
  const last = hunks.at(-1);
  if (!last) return 1;
  return String(Math.max(last.oldStart + last.oldLines, last.newStart + last.newLines, 2) - 1).length;
}

const decimal = new Intl.NumberFormat('es-ES', { maximumFractionDigits: 1 });

/** `512 B`, `12,3 KB`, `4 MB`. */
export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ['KB', 'MB', 'GB'];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${decimal.format(value)} ${units[unit]}`;
}

const MODES: Record<string, string> = {
  '100644': 'fichero',
  '100755': 'ejecutable',
  '120000': 'enlace simbólico',
  '160000': 'submódulo',
};

/** `Modo: 100644 (fichero) → 100755 (ejecutable)` when the mode changed; `null` otherwise. */
export function modeChange(oldMode: string | null, newMode: string | null): string | null {
  if (!oldMode || !newMode || oldMode === newMode) return null;
  const name = (mode: string) => (MODES[mode] ? `${mode} (${MODES[mode]})` : mode);
  return `Modo: ${name(oldMode)} → ${name(newMode)}`;
}

function sizes(oldSize: number | null, newSize: number | null): string {
  if (oldSize !== null && newSize !== null) return `${formatSize(oldSize)} → ${formatSize(newSize)}`;
  return formatSize(oldSize ?? newSize ?? 0);
}

/** What the view says instead of lines, or `null` when there are lines to show. */
export function diffMessage(c: DiffContent): string | null {
  const short = (id: string) => id.slice(0, 7);
  switch (c.type) {
    case 'text':
      return c.hunks.length > 0 ? null : 'Solo cambian los finales de línea (CRLF o LF, o el salto de línea del final)';
    case 'unchanged':
      return 'El contenido no cambia, solo el modo';
    case 'binary':
      return `Fichero binario, sin diff de texto: ${sizes(c.oldSize, c.newSize)}`;
    case 'tooLarge':
      return `Demasiado grande para compararlo (más de 2 MB): ${sizes(c.oldSize, c.newSize)}`;
    case 'submodule':
      if (c.old && c.new) return `Submódulo: pasa de ${short(c.old)} a ${short(c.new)}`;
      return c.new ? `Submódulo añadido en ${short(c.new)}` : `Submódulo quitado; estaba en ${short(c.old ?? '')}`;
    case 'missing':
      return 'El contenido no está en este clon parcial, y Delfos no lo descarga';
  }
}
