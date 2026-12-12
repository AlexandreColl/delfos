import type { MenuItem } from './contextmenu';

/** How many repositories the recent list keeps. */
export const MAX_RECENT = 10;

/** Windows paths name the same folder whatever their case, their slashes or a trailing one. */
const pathKey = (path: string) => path.replace(/\//g, '\\').replace(/\\+$/, '').toLowerCase();

export const samePath = (a: string, b: string) => pathKey(a) === pathKey(b);

export function removeRecent(list: string[], path: string): string[] {
  return list.filter((p) => !samePath(p, path));
}

/** The list with `path` first, once (as it was given this time), and the oldest ones over `MAX_RECENT` left out. */
export function addRecent(list: string[], path: string): string[] {
  return [path, ...removeRecent(list, path)].slice(0, MAX_RECENT);
}

/** The remembered list; anything that is not a list of paths counts as empty. */
export function parseRecent(raw: string | null): string[] {
  try {
    const value: unknown = JSON.parse(raw ?? '[]');
    if (!Array.isArray(value)) return [];
    return value.filter((p): p is string => typeof p === 'string' && p !== '').slice(0, MAX_RECENT);
  } catch {
    return [];
  }
}

/** `delfos` in `C:\Users\alex\Documents` for `C:\Users\alex\Documents\delfos`. */
export function splitRepoPath(path: string): { name: string; folder: string } {
  const trimmed = path.replace(/[\\/]+$/, '');
  const cut = Math.max(trimmed.lastIndexOf('\\'), trimmed.lastIndexOf('/'));
  if (cut < 0) return { name: trimmed, folder: '' };
  const folder = trimmed.slice(0, cut);
  // The root keeps its slash: `C:\`, `/`.
  return {
    name: trimmed.slice(cut + 1),
    folder: folder === '' || folder.endsWith(':') ? `${folder}${trimmed[cut]}` : folder,
  };
}

/** The entries of the recent list: the other repositories, newest first, each with its folder. */
export function recentMenu(list: string[], current: string | null): MenuItem[] {
  return list
    .filter((p) => current === null || !samePath(p, current))
    .map((path) => {
      const { name, folder } = splitRepoPath(path);
      return { label: name, detail: folder, action: { kind: 'open-repo', path } };
    });
}
