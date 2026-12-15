import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formatCount } from './detail';
import { copiedNotice, initials, relativeTime } from './format';
import { locale } from './i18n.svelte';

describe('initials', () => {
  it('takes the first letters of the first and last words', () => {
    expect(initials('Ana María Ruiz')).toBe('AR');
  });
  it('takes two letters of a single word', () => {
    expect(initials('bot')).toBe('BO');
  });
  it('falls back to a question mark for an empty name', () => {
    expect(initials('   ')).toBe('?');
  });
});

describe('relativeTime', () => {
  const now = new Date('2026-12-01T12:00:00Z');
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(now);
  });
  afterEach(() => vi.useRealTimers());

  const ago = (seconds: number) => now.getTime() / 1000 - seconds;

  it('says "ahora" for less than a minute', () => {
    expect(relativeTime(ago(30))).toBe('ahora');
  });
  it('uses the largest whole unit', () => {
    expect(relativeTime(ago(3 * 3600))).toBe('hace 3 horas');
    expect(relativeTime(ago(4 * 24 * 3600))).toBe('hace 4 días');
    expect(relativeTime(ago(2 * 365 * 24 * 3600))).toBe('hace 2 años');
  });
  it('uses natural words for one unit', () => {
    expect(relativeTime(ago(24 * 3600))).toBe('ayer');
  });
  it('writes relative dates and numbers in the chosen language', () => {
    locale.lang = 'ca';
    expect(relativeTime(ago(3 * 24 * 3600))).toBe('fa 3 dies');
    expect(relativeTime(ago(30))).toBe('ara');
    expect(formatCount(12345)).toBe('12.345');
    locale.lang = 'en';
    expect(relativeTime(ago(3 * 24 * 3600))).toBe('3 days ago');
    expect(relativeTime(ago(24 * 3600))).toBe('yesterday');
    expect(formatCount(12345)).toBe('12,345');
    locale.lang = 'es';
    expect(relativeTime(ago(3 * 24 * 3600))).toBe('hace 3 días');
    expect(formatCount(12345)).toBe('12.345');
  });
});

describe('copiedNotice', () => {
  it('shows short single-line texts whole', () => {
    expect(copiedNotice('4c1427dc0de92d24d8c80c17a715a04d41e0d23b')).toBe(
      'Copiado: 4c1427dc0de92d24d8c80c17a715a04d41e0d23b',
    );
  });
  it('shows only the first line of a message, and says there is more', () => {
    expect(copiedNotice('Fix the panel\n\nLong body')).toBe('Copiado: Fix the panel…');
  });
  it('cuts long lines', () => {
    expect(copiedNotice('x'.repeat(100), 10)).toBe(`Copiado: ${'x'.repeat(10)}…`);
  });
});
