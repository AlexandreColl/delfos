import type { MenuItem } from './contextmenu';
import { LANG_NAMES, LANGS, m, type LangChoice } from './i18n.svelte';

/** The theme chosen in the settings menu: the system one unless the user picks light or dark. */
export type Theme = 'system' | 'light' | 'dark';

/** What was saved; anything else, or nothing, means following the system. */
export function parseTheme(raw: string | null): Theme {
  return raw === 'light' || raw === 'dark' ? raw : 'system';
}

/** The settings menu: the theme and the language, each a group with the chosen option marked. */
export function settingsMenu(theme: Theme, lang: LangChoice): MenuItem[] {
  const t = m().settings;
  const themes: MenuItem[] = (['system', 'light', 'dark'] as const).map((value, i) => ({
    label: t[value],
    action: { kind: 'theme', theme: value },
    checked: value === theme,
    group: i === 0 ? t.theme : undefined,
  }));
  const langs: MenuItem[] = (['system', ...LANGS] as const).map((value, i) => ({
    label: value === 'system' ? t.system : LANG_NAMES[value],
    action: { kind: 'lang', lang: value },
    checked: value === lang,
    group: i === 0 ? t.language : undefined,
  }));
  return [...themes, ...langs];
}
