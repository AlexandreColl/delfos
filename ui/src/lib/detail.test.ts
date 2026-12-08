import { describe, expect, it } from 'vitest';
import type { ChangedFile, Signature } from './api';
import { changeTitle, formatOffset, moreFiles, recordedTime, reflow, showCommitter, splitPath } from './detail';

const ana: Signature = { name: 'Ana', email: 'ana@example.com', time: 1_772_352_000, offset: 7200 };

describe('formatOffset', () => {
  it('writes hours and minutes with a sign', () => {
    expect(formatOffset(7200)).toBe('+02:00');
    expect(formatOffset(-19_800)).toBe('-05:30');
    expect(formatOffset(0)).toBe('+00:00');
  });
});

describe('recordedTime', () => {
  it('shows the time in the zone it was recorded in, whatever the viewer zone', () => {
    // 2026-03-01 08:00 UTC, recorded at +02:00.
    expect(recordedTime(ana)).toMatch(/1 mar 2026, 10:00 \(\+02:00\)$/);
    expect(recordedTime({ time: ana.time, offset: -18_000 })).toMatch(/1 mar 2026, 3:00 \(-05:00\)$/);
  });
});

describe('showCommitter', () => {
  it('hides the committer when it is the author at the same moment', () => {
    expect(showCommitter(ana, { ...ana })).toBe(false);
  });
  it('shows it for another person or another time', () => {
    expect(showCommitter(ana, { ...ana, name: 'Bea', email: 'bea@example.com' })).toBe(true);
    expect(showCommitter(ana, { ...ana, time: ana.time + 60 })).toBe(true);
    expect(showCommitter(ana, { ...ana, offset: 0 })).toBe(true);
  });
});

describe('reflow', () => {
  it('joins the wrapped lines of a paragraph and keeps the paragraphs', () => {
    expect(reflow('Looking at a released version was\nthe one common task.\n\nA detached HEAD\nbrings a risk.')).toBe(
      'Looking at a released version was the one common task.\n\nA detached HEAD brings a risk.',
    );
  });
  it('keeps lists, indented code and trailers on their own lines', () => {
    const body =
      'Changes:\n- one\n- two\n1. first\n\n    cargo test\n\nRun:\n    pnpm test\n\nSigned-off-by: Ana <a@x>';
    expect(reflow(body)).toBe(body);
  });
  it('carries on a list item with the indented lines that follow it', () => {
    expect(reflow('- specs/: one per\n  feature;\n  tests/x.py checks\n  them\n- docs/: the rest')).toBe(
      '- specs/: one per feature; tests/x.py checks them\n- docs/: the rest',
    );
    expect(reflow('1. top\n   wrapped\n   - nested\n     wrapped too\n\n    code')).toBe(
      '1. top wrapped\n   - nested wrapped too\n\n    code',
    );
    expect(reflow('- fix the build\n  note: it was slow')).toBe('- fix the build note: it was slow');
  });
  it('handles Windows line endings and a single line', () => {
    expect(reflow('a\r\nb')).toBe('a b');
    expect(reflow('only')).toBe('only');
  });
});

describe('splitPath', () => {
  it('separates the file name from its folder', () => {
    expect(splitPath('ui/src/App.svelte')).toEqual({ name: 'App.svelte', dir: 'ui/src' });
    expect(splitPath('README.md')).toEqual({ name: 'README.md', dir: '' });
  });
});

describe('changeTitle', () => {
  it('names the change and, for a rename, where the file came from', () => {
    const file = (f: Partial<ChangedFile>): ChangedFile => ({ kind: 'modified', path: 'a.txt', from: null, ...f });
    expect(changeTitle(file({}))).toBe('Modificado: a.txt');
    expect(changeTitle(file({ kind: 'deleted' }))).toBe('Borrado: a.txt');
    expect(changeTitle(file({ kind: 'renamed', path: 'docs/a.txt', from: 'a.txt' }))).toBe(
      'Renombrado: a.txt → docs/a.txt',
    );
  });
});

describe('moreFiles', () => {
  const files: ChangedFile[] = [{ kind: 'added', path: 'a', from: null }];
  it('says how many files the core left out', () => {
    expect(moreFiles({ files, total: 1 })).toBe('');
    expect(moreFiles({ files, total: 2 })).toBe('Y 1 fichero más');
    expect(moreFiles({ files, total: 12_346 })).toBe('Y 12.345 ficheros más');
  });
});
