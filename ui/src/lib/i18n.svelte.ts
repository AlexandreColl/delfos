// The interface language (spec 0015): the system one unless another is chosen in the settings menu. Components and
// helpers read the texts through `m()` and the date and number formats through `fmt()`, so a change of language
// reaches everything on screen at once.

import type { AppError } from './api';
import { ca } from './messages/ca';
import { en } from './messages/en';
import { es, type Messages } from './messages/es';
import * as storage from './storage';

export type Lang = 'ca' | 'es' | 'en';
/** What the settings menu offers: the system language, or one of them. */
export type LangChoice = 'system' | Lang;

export const LANGS: Lang[] = ['ca', 'es', 'en'];
/** Each language by its own name, as the menu lists them whatever language is on screen. */
export const LANG_NAMES: Record<Lang, string> = { ca: 'Català', es: 'Castellano', en: 'English' };

const MESSAGES: Record<Lang, Messages> = { ca, es, en };
const LOCALES: Record<Lang, string> = { ca: 'ca-ES', es: 'es-ES', en: 'en-US' };
const LANG_KEY = 'delfos.lang';

/** Catalan, Spanish or English from a language tag such as `ca-ES` or `en-GB`; English for any other language. */
export function systemLang(tag: string): Lang {
  const base = tag.toLowerCase().split('-')[0];
  return base === 'ca' || base === 'es' ? base : 'en';
}

/** What was saved; anything else, or nothing, means the system language. */
export function parseLang(raw: string | null): LangChoice {
  return raw === 'ca' || raw === 'es' || raw === 'en' ? raw : 'system';
}

/** The WebView2 follows the language of Windows. */
const resolve = (choice: LangChoice): Lang => (choice === 'system' ? systemLang(navigator.language) : choice);

const savedChoice = parseLang(storage.load(LANG_KEY));

/** The chosen language and the one on screen. */
export const locale = $state({ choice: savedChoice, lang: resolve(savedChoice) });

/** Changes the language, and remembers it. */
export function setLang(choice: LangChoice) {
  locale.choice = choice;
  locale.lang = resolve(choice);
  storage.save(LANG_KEY, choice);
}

/** The texts in the language on screen. */
export const m = (): Messages => MESSAGES[locale.lang];

function formats(lang: Lang) {
  const tag = LOCALES[lang];
  return {
    relative: new Intl.RelativeTimeFormat(tag, { numeric: 'auto' }),
    date: new Intl.DateTimeFormat(tag, { dateStyle: 'medium', timeStyle: 'short' }),
    /** In UTC: the caller has already moved the time to the zone it was recorded in. */
    recorded: new Intl.DateTimeFormat(tag, { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' }),
    count: new Intl.NumberFormat(tag),
    decimal: new Intl.NumberFormat(tag, { maximumFractionDigits: 1 }),
  };
}

const FORMATS: Record<Lang, ReturnType<typeof formats>> = { ca: formats('ca'), es: formats('es'), en: formats('en') };

/** Date and number formats in the language on screen. */
export const fmt = () => FORMATS[locale.lang];

/** What the UI itself can fail with, besides the errors of the core and the commands. */
export type UiError = AppError | { code: 'clipboard' | 'update-check' | 'update' | 'update-signature'; detail: string };

function isUiError(e: unknown): e is UiError {
  return typeof e === 'object' && e !== null && typeof (e as { code?: unknown }).code === 'string';
}

/** An error in the language on screen (ADR 0015). Anything that is not one of ours is shown as it is. */
export function errorText(e: unknown): string {
  if (!isUiError(e)) return String(e);
  const t = m().errors;
  switch (e.code) {
    case 'discover':
      return t.discover(e.detail);
    case 'references':
      return t.references(e.detail);
    case 'walk':
      return t.walk(e.detail);
    case 'commit':
      return t.commit(e.detail);
    case 'diff':
      return t.diff(e.detail);
    case 'file-not-found':
      return t.fileNotFound(e.detail);
    case 'bare':
      return t.bare;
    case 'branch-not-found':
      return t.branchNotFound(e.detail);
    case 'tag-not-found':
      return t.tagNotFound(e.detail);
    case 'in-other-worktree':
      return t.inOtherWorktree(e.detail);
    case 'local-changes':
      return t.localChanges(e.detail.join(', '));
    case 'would-leave-commits':
      return t.wouldLeaveCommits(e.detail, fmt().count.format(e.detail));
    case 'unreferenced-check':
      return t.unreferencedCheck(e.detail);
    case 'git-not-found':
      return t.gitNotFound;
    case 'git':
      return t.git(e.detail);
    case 'no-repository':
      return t.noRepository;
    case 'task':
      return t.task(e.detail);
    case 'clipboard':
      return t.clipboard(e.detail);
    case 'update-check':
      return t.updateCheck(e.detail);
    case 'update':
      return t.update(e.detail);
    case 'update-signature':
      return t.updateSignature(e.detail);
    default: {
      // Every code has a case above, or this does not compile. At run time, a code from a newer core.
      const unknown: never = e;
      return (unknown as { code: string }).code;
    }
  }
}
