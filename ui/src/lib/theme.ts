import type { MenuItem } from './contextmenu';

/** The theme chosen in the toolbar: the system one unless the user picks light or dark. */
export type Theme = 'system' | 'light' | 'dark';

const LABELS: Record<Theme, string> = { system: 'Como el sistema', light: 'Claro', dark: 'Oscuro' };

/** What was saved; anything else, or nothing, means following the system. */
export function parseTheme(raw: string | null): Theme {
  return raw === 'light' || raw === 'dark' ? raw : 'system';
}

export function themeLabel(theme: Theme): string {
  return LABELS[theme];
}

export function themeMenu(current: Theme): MenuItem[] {
  return (['system', 'light', 'dark'] as const).map((theme) => ({
    label: LABELS[theme],
    action: { kind: 'theme', theme },
    checked: theme === current,
  }));
}
