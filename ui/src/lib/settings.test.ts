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
  it('lists the theme, the language and the updates in the settings menu, marking the chosen ones', () => {
    const items = settingsMenu('dark', 'ca', true, true);
    expect(items.map((item) => [item.group ?? '', item.label, item.checked])).toEqual([
      ['Tema', 'Como el sistema', false],
      ['', 'Claro', false],
      ['', 'Oscuro', true],
      ['Idioma', 'Como el sistema', false],
      ['', 'Català', true],
      ['', 'Castellano', false],
      ['', 'English', false],
      ['Actualizaciones', 'Buscar al abrir Delfos', true],
      ['', 'Buscar ahora', undefined],
    ]);
    expect(items[2].action).toEqual({ kind: 'theme', theme: 'dark' });
    expect(items[4].action).toEqual({ kind: 'lang', lang: 'ca' });
  });

  it('turns the search for updates on start off and on, and does not look while it cannot', () => {
    const [on, now] = settingsMenu('system', 'system', true, true).slice(-2);
    expect(on.action).toEqual({ kind: 'updates-on-start', on: false });
    expect(now).toMatchObject({ action: { kind: 'updates-now' }, disabled: false });
    const [off, notNow] = settingsMenu('system', 'system', false, false).slice(-2);
    expect(off).toMatchObject({ action: { kind: 'updates-on-start', on: true }, checked: false });
    expect(notNow.disabled).toBe(true);
  });

  it('names the languages in their own language whatever language is on screen', () => {
    locale.lang = 'en';
    expect(settingsMenu('system', 'system', true, true).map((item) => item.label)).toEqual([
      'Same as the system',
      'Light',
      'Dark',
      'Same as the system',
      'Català',
      'Castellano',
      'English',
      'Check when Delfos opens',
      'Check now',
    ]);
  });
});
