import type { MenuItem } from './contextmenu';
import { LANG_NAMES, LANGS, m, type LangChoice } from './i18n.svelte';

/** The theme chosen in the settings menu: the system one unless the user picks light or dark. */
export type Theme = 'system' | 'light' | 'dark';

/** What was saved; anything else, or nothing, means following the system. */
export function parseTheme(raw: string | null): Theme {
  return raw === 'light' || raw === 'dark' ? raw : 'system';
}

/**
 * The settings menu: the theme and the language, each a group with the chosen option marked, and the updates (spec
 * 0019): `onStart`, whether Delfos looks for a new version when it opens; `canLook`, whether it can look now.
 */
export function settingsMenu(theme: Theme, lang: LangChoice, onStart: boolean, canLook: boolean): MenuItem[] {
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
  const updates: MenuItem[] = [
    {
      label: t.updatesOnStart,
      action: { kind: 'updates-on-start', on: !onStart },
      checked: onStart,
      toggle: true,
      group: t.updates,
    },
    { label: t.updatesNow, action: { kind: 'updates-now' }, disabled: !canLook },
  ];
  return [...themes, ...langs, ...updates];
}
