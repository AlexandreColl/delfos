import { beforeEach } from 'vitest';

// Node's own localStorage warns on every use when it has no file to keep it in, and the tests need none: without it,
// `storage` remembers nothing, as when the WebView blocks it.
Object.defineProperty(globalThis, 'localStorage', { value: undefined, configurable: true });

const { locale } = await import('./lib/i18n.svelte');

// The tests read the texts in Spanish, whatever the language of the machine that runs them.
beforeEach(() => {
  locale.choice = 'es';
  locale.lang = 'es';
});
