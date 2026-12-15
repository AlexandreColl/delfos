import { describe, expect, it } from 'vitest';
import { locale } from './i18n.svelte';
import { parseTheme, settingsMenu } from './settings';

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

describe('settingsMenu', () => {
  it('lists the theme and the language in the settings menu, marking the chosen ones', () => {
    const items = settingsMenu('dark', 'ca');
    expect(items.map((item) => [item.group ?? '', item.label, item.checked])).toEqual([
      ['Tema', 'Como el sistema', false],
      ['', 'Claro', false],
      ['', 'Oscuro', true],
      ['Idioma', 'Como el sistema', false],
      ['', 'Català', true],
      ['', 'Castellano', false],
      ['', 'English', false],
    ]);
    expect(items[2].action).toEqual({ kind: 'theme', theme: 'dark' });
    expect(items[4].action).toEqual({ kind: 'lang', lang: 'ca' });
  });

  it('names the languages in their own language whatever language is on screen', () => {
    locale.lang = 'en';
    expect(settingsMenu('system', 'system').map((item) => item.label)).toEqual([
      'Same as the system',
      'Light',
      'Dark',
      'Same as the system',
      'Català',
      'Castellano',
      'English',
    ]);
  });
});
