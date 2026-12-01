import type { RefLabel } from './api';

export interface Badge {
  name: string;
  local: boolean;
  remote: boolean;
  tag: boolean;
  current: boolean;
}

/**
 * Turns the references of a commit into badges. A local branch and its remote counterpart on the
 * same commit (`main` and `origin/main`) share one badge with both icons. Order is kept: local
 * branches first, then remotes without a local branch, then tags.
 */
export function groupBadges(refs: RefLabel[]): Badge[] {
  const out: Badge[] = [];
  const locals = new Map<string, Badge>();
  for (const r of refs) {
    if (r.kind !== 'local') continue;
    const badge = { name: r.name, local: true, remote: false, tag: false, current: r.current };
    locals.set(r.name, badge);
    out.push(badge);
  }
  for (const r of refs) {
    if (r.kind !== 'remote') continue;
    const short = r.name.slice(r.name.indexOf('/') + 1);
    const local = locals.get(short);
    if (local) local.remote = true;
    else out.push({ name: r.name, local: false, remote: true, tag: false, current: false });
  }
  for (const r of refs) {
    if (r.kind === 'tag') out.push({ name: r.name, local: false, remote: false, tag: true, current: false });
  }
  return out;
}
