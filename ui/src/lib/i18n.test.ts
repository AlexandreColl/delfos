import { describe, expect, it } from 'vitest';
import { errorText, locale, parseLang, systemLang } from './i18n.svelte';

describe('systemLang', () => {
  it('uses the system language when it is Catalan, Spanish or English, and English otherwise', () => {
    expect(systemLang('ca-ES')).toBe('ca');
    expect(systemLang('ca-ES-valencia')).toBe('ca');
    expect(systemLang('es')).toBe('es');
    expect(systemLang('es-MX')).toBe('es');
    expect(systemLang('en-GB')).toBe('en');
    expect(systemLang('fr-FR')).toBe('en');
    expect(systemLang('eu-ES')).toBe('en');
    expect(systemLang('')).toBe('en');
  });
});

describe('parseLang', () => {
  it('reads the stored language and falls back to the system one', () => {
    expect(parseLang('ca')).toBe('ca');
    expect(parseLang('es')).toBe('es');
    expect(parseLang('en')).toBe('en');
    expect(parseLang('system')).toBe('system');
    expect(parseLang(null)).toBe('system');
    expect(parseLang('fr')).toBe('system');
    expect(parseLang('EN')).toBe('system');
  });
});

describe('errorText', () => {
  it('writes core errors in the chosen language', () => {
    const notFound = { code: 'branch-not-found', detail: 'feature/x' };
    expect(errorText(notFound)).toBe('La rama feature/x no existe');
    locale.lang = 'ca';
    expect(errorText(notFound)).toBe('La branca feature/x no existeix');
    locale.lang = 'en';
    expect(errorText(notFound)).toBe('Branch feature/x does not exist');
    expect(errorText({ code: 'bare' })).toBe('The repository has no working tree (it is bare)');
    expect(errorText({ code: 'local-changes', detail: ['a.txt', 'b.txt'] })).toBe(
      'You have uncommitted changes that switching branches would lose: a.txt, b.txt',
    );
    expect(errorText({ code: 'in-other-worktree', detail: { branch: 'main', path: 'C:/w' } })).toBe(
      'Branch main is checked out in another worktree: C:/w',
    );
  });

  it('keeps what gitoxide or git said as it is', () => {
    locale.lang = 'ca';
    expect(errorText({ code: 'discover', detail: 'no such directory' })).toBe(
      "No s'ha trobat cap repositori git en aquest camí: no such directory",
    );
  });

  it('counts the commits a switch would leave behind in the chosen language', () => {
    expect(errorText({ code: 'would-leave-commits', detail: 1 })).toContain('1 commit que no está');
    locale.lang = 'en';
    expect(errorText({ code: 'would-leave-commits', detail: 1234 })).toContain('has 1,234 commits on no branch');
  });

  it('shows anything else as it came', () => {
    expect(errorText('plain text')).toBe('plain text');
    expect(errorText(new Error('boom'))).toBe('Error: boom');
    expect(errorText({ code: 'from-a-newer-core' })).toBe('from-a-newer-core');
  });
});
