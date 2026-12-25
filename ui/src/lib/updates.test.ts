import { describe, expect, it } from 'vitest';
import { errorText, locale } from './i18n.svelte';
import { offerLabel, parseOnStart, percentOf, updateError } from './updates';

describe('parseOnStart', () => {
  it('looks on start unless it was turned off', () => {
    expect(parseOnStart(null)).toBe(true);
    expect(parseOnStart('on')).toBe(true);
    expect(parseOnStart('')).toBe(true);
    expect(parseOnStart('off')).toBe(false);
  });
});

describe('percentOf', () => {
  it('shows how much is downloaded', () => {
    expect(percentOf(0, 200)).toBe(0);
    expect(percentOf(81, 200)).toBe(40);
    expect(percentOf(199, 200)).toBe(99);
    expect(percentOf(200, 200)).toBe(100);
  });

  it('never goes over the end, and says nothing without the size', () => {
    expect(percentOf(300, 200)).toBe(100);
    expect(percentOf(81, undefined)).toBeNull();
    expect(percentOf(81, 0)).toBeNull();
  });
});

describe('updateError', () => {
  it('says apart that the signature is not valid', () => {
    for (const text of [
      'The signature was created with a different key than the one provided',
      'The update was signed for version 0.6.9 but the update endpoint announced version 0.7.0.',
    ]) {
      expect(errorText(updateError(text))).toBe(
        `La firma de la versión descargada no es válida, así que no se ha instalado (${text})`,
      );
    }
  });

  it('keeps the reason of any other failure', () => {
    expect(errorText(updateError('error decoding response body'))).toBe(
      'No se ha podido descargar o instalar la versión nueva; sigue la que tenías (error decoding response body)',
    );
  });
});

describe('offerLabel', () => {
  it('offers the new version by its number', () => {
    expect(offerLabel({ version: '0.7.0' })).toBe('Actualizar a la 0.7.0');
    locale.lang = 'ca';
    expect(offerLabel({ version: '0.7.0' })).toBe('Actualitza a la 0.7.0');
    locale.lang = 'en';
    expect(offerLabel({ version: '0.7.0' })).toBe('Update to 0.7.0');
  });

  it('says how much is downloaded once it is known', () => {
    expect(offerLabel({ version: '0.7.0', percent: null })).toBe('Descargando…');
    expect(offerLabel({ version: '0.7.0', percent: 40 })).toBe('Descargando… 40 %');
    locale.lang = 'en';
    expect(offerLabel({ version: '0.7.0', percent: 40 })).toBe('Downloading… 40%');
  });
});
