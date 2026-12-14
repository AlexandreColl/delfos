import { describe, expect, it } from 'vitest';
import { parseTheme, themeMenu } from './theme';

describe('parseTheme', () => {
  it('reads the stored theme and falls back to the system one', () => {
    expect(parseTheme('light')).toBe('light');
    expect(parseTheme('dark')).toBe('dark');
    expect(parseTheme(null)).toBe('system');
    expect(parseTheme('system')).toBe('system');
    expect(parseTheme('Dark')).toBe('system');
    expect(parseTheme('')).toBe('system');
  });
});

describe('themeMenu', () => {
  it('marks the chosen theme in the menu', () => {
    expect(themeMenu('dark')).toEqual([
      { label: 'Como el sistema', action: { kind: 'theme', theme: 'system' }, checked: false },
      { label: 'Claro', action: { kind: 'theme', theme: 'light' }, checked: false },
      { label: 'Oscuro', action: { kind: 'theme', theme: 'dark' }, checked: true },
    ]);
    expect(themeMenu('system').map((item) => item.checked)).toEqual([true, false, false]);
  });
});
