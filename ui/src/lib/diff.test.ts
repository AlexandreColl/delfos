import { describe, expect, it } from 'vitest';
import type { Hunk } from './api';
import { diffMessage, diffRows, formatSize, hunkHeader, lineDigits, modeChange, widestRow } from './diff';

const hunk: Hunk = {
  oldStart: 2,
  oldLines: 4,
  newStart: 2,
  newLines: 4,
  lines: [
    { kind: 'context', old: 2, new: 2, text: 'a' },
    { kind: 'removed', old: 3, new: null, text: 'b' },
    { kind: 'added', old: null, new: 3, text: 'B' },
    { kind: 'context', old: 4, new: 4, text: 'c' },
  ],
};

describe('hunkHeader', () => {
  it('writes the ranges as git does', () => {
    expect(hunkHeader(hunk)).toBe('@@ -2,4 +2,4 @@');
    expect(hunkHeader({ ...hunk, oldStart: 0, oldLines: 0, newStart: 1, newLines: 1 })).toBe('@@ -0,0 +1 @@');
  });
});

describe('diffRows', () => {
  it('puts each header before its lines', () => {
    const rows = diffRows([hunk, { ...hunk, oldStart: 20, newStart: 20 }]);
    expect(rows.map((r) => r.type)).toEqual([
      'hunk',
      'context',
      'removed',
      'added',
      'context',
      'hunk',
      'context',
      'removed',
      'added',
      'context',
    ]);
    expect(rows[2]).toEqual({ type: 'removed', old: 3, new: null, text: 'b' });
  });
});

describe('widestRow', () => {
  it('counts tabs up to the next stop', () => {
    const rows = diffRows([{ ...hunk, lines: [{ kind: 'added', old: null, new: 1, text: 'ab\tc' }] }]);
    // `@@ -2,4 +2,4 @@` is 15 columns; `ab⇥c` is 5 (the tab goes from column 2 to 4).
    expect(widestRow(rows)).toBe(15);
    expect(widestRow([{ type: 'added', old: null, new: 1, text: '\t\tlong line' }])).toBe(17);
  });
});

describe('lineDigits', () => {
  it('fits the biggest line number', () => {
    expect(lineDigits([])).toBe(1);
    expect(lineDigits([hunk])).toBe(1);
    expect(lineDigits([{ ...hunk, newStart: 9998, newLines: 4 }])).toBe(5);
  });
});

describe('formatSize', () => {
  it('uses the closest unit with one decimal', () => {
    expect(formatSize(512)).toBe('512 B');
    expect(formatSize(12_595)).toBe('12,3 KB');
    expect(formatSize(4 * 1024 * 1024)).toBe('4 MB');
  });
});

describe('modeChange', () => {
  it('names the modes only when they change', () => {
    expect(modeChange('100644', '100755')).toBe('Modo: 100644 (fichero) → 100755 (ejecutable)');
    expect(modeChange('100644', '100644')).toBeNull();
    expect(modeChange(null, '100644')).toBeNull();
  });
});

describe('diffMessage', () => {
  it('explains what has no lines to show', () => {
    expect(diffMessage({ type: 'text', hunks: [hunk], added: 1, removed: 1, truncated: false })).toBeNull();
    expect(diffMessage({ type: 'text', hunks: [], added: 0, removed: 0, truncated: false })).toMatch(
      /finales de línea/,
    );
    expect(diffMessage({ type: 'binary', oldSize: 2048, newSize: 3072 })).toBe(
      'Fichero binario, sin diff de texto: 2 KB → 3 KB',
    );
    expect(diffMessage({ type: 'binary', oldSize: null, newSize: 100 })).toBe(
      'Fichero binario, sin diff de texto: 100 B',
    );
    expect(diffMessage({ type: 'submodule', old: 'a'.repeat(40), new: 'b'.repeat(40) })).toBe(
      'Submódulo: pasa de aaaaaaa a bbbbbbb',
    );
    expect(diffMessage({ type: 'submodule', old: null, new: 'b'.repeat(40) })).toBe('Submódulo añadido en bbbbbbb');
    expect(diffMessage({ type: 'missing' })).toMatch(/clon parcial/);
  });
});
