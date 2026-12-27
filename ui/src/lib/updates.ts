// Updates from Delfos itself (spec 0019). The updater plugin of Tauri looks for the new version, downloads it and checks
// its signature; here is what the window needs to show it.

import { m, type UiError } from './i18n.svelte';

/** A new version. While it is being downloaded it also has how much of it is here, `null` until its size is known. */
export interface Offer {
  version: string;
  percent?: number | null;
}

/** Whether Delfos looks for a new version when it opens: yes, unless it was turned off. */
export function parseOnStart(raw: string | null): boolean {
  return raw !== 'off';
}

/** How much of the download is here, never 100 % before its end; `null` if its size is not known. */
export function percentOf(done: number, size: number | undefined): number | null {
  if (!size) return null;
  return Math.min(100, Math.floor((done / size) * 100));
}

/** What to say when an update fails. The plugin only gives a text, in English, and all about the signature say so. */
export function updateError(e: unknown): UiError {
  const detail = String(e);
  return { code: /\bsign(ed|ature)\b/i.test(detail) ? 'update-signature' : 'update', detail };
}

/** What the button of the strip says. */
export function offerLabel({ version, percent }: Offer): string {
  const t = m().updates;
  return percent === undefined ? t.update(version) : t.downloading(percent);
}
