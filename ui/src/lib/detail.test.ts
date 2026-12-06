import { describe, expect, it } from 'vitest';
import type { Signature } from './api';
import { formatOffset, recordedTime, reflow, showCommitter } from './detail';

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
    const body = 'Changes:\n- one\n- two\n  still two\n1. first\n\n    cargo test\n\nSigned-off-by: Ana <a@x>';
    expect(reflow(body)).toBe(body);
  });
  it('handles Windows line endings and a single line', () => {
    expect(reflow('a\r\nb')).toBe('a b');
    expect(reflow('only')).toBe('only');
  });
});
