import type { Branches, LocalBranch, RemoteBranch } from './api';

/** A local branch shown on its own, or a folder (`feature/`) with its branches. */
export type LocalItem =
  { type: 'branch'; branch: LocalBranch } | { type: 'folder'; name: string; branches: LocalBranch[] };

/**
 * Groups local branches by folder, keeping the order the core gives (main, develop, branches
 * without folder, then folders). A folder with a single branch is still a folder: it says which kind
 * of branch it is.
 */
export function groupLocal(branches: LocalBranch[]): LocalItem[] {
  const items: LocalItem[] = [];
  for (const branch of branches) {
    if (branch.folder === null) {
      items.push({ type: 'branch', branch });
      continue;
    }
    const last = items[items.length - 1];
    if (last?.type === 'folder' && last.name === branch.folder) last.branches.push(branch);
    else items.push({ type: 'folder', name: branch.folder, branches: [branch] });
  }
  return items;
}

const matches = (query: string, ...texts: (string | null | undefined)[]) =>
  texts.some((t) => t?.toLowerCase().includes(query));

/** Keeps only the entries whose name contains `query` (case-insensitive). Empty sections stay empty. */
export function filterBranches(branches: Branches, query: string): Branches {
  const q = query.trim().toLowerCase();
  if (!q) return branches;
  return {
    ...branches,
    local: branches.local.filter((b) => matches(q, b.name)),
    remotes: branches.remotes
      .map((g) => ({ ...g, branches: g.branches.filter((b: RemoteBranch) => matches(q, b.name)) }))
      .filter((g) => g.branches.length > 0),
    worktrees: branches.worktrees.filter((w) => matches(q, w.name, w.branch)),
    tags: branches.tags.filter((t) => matches(q, t.name)),
  };
}

/**
 * With a single remote, its branches go straight under «Remotas» with their full name (`origin/main`), the
 * one the graph and git give them: a folder would only add a level. With several, each remote keeps its
 * folder, because each one can have its own `main`. Decided on every branch, not on those the filter
 * leaves, so the list keeps its shape while filtering.
 */
export function flatRemotes(branches: Branches): boolean {
  return branches.remotes.length === 1;
}

/** `origin/` in `origin/feature/x`: what the remote adds to the branch name, shown dimmed. */
export function remotePrefix(branch: RemoteBranch): string {
  return branch.name.slice(0, branch.name.length - branch.short.length);
}

/**
 * The label on the Local header when the repository uses gitflow, or null. It says «gitflow» whether
 * `git flow init` configured it or a `develop` branch gives it away: that configuration lives in each
 * clone's `.git/config` and is never pushed, so most clones of a gitflow team do not have it. The
 * tooltip says which of the two it is.
 */
export function flowLabel(flow: Branches['flow']): { text: string; title: string } | null {
  if (flow.source === 'none') return null;
  return {
    text: 'gitflow',
    title:
      flow.source === 'config'
        ? 'Configurado con git flow init'
        : 'Deducido de la rama develop: este clon no tiene la configuración de git flow init',
  };
}

/** `↑2 ↓1`, or an empty string when the branch is up to date or has no upstream. */
export function aheadBehind(branch: LocalBranch): string {
  const up = branch.upstream;
  if (!up || up.gone) return '';
  return [up.ahead > 0 ? `↑${up.ahead}` : '', up.behind > 0 ? `↓${up.behind}` : ''].filter(Boolean).join(' ');
}

/**
 * The tag a detached `HEAD` sits on, to say «HEAD desacoplado en v1.0.0» instead of a bare commit id.
 * With several tags on that commit, the newest version (tags come sorted newest first).
 */
export function detachedTag(branches: Branches): string | null {
  if (!branches.detached) return null;
  return branches.tags.find((t) => t.current)?.name ?? null;
}
