import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type SegmentKind = 'top' | 'bottom' | 'pass';

/** A piece of graph edge inside one row; see `crates/delfos-core/src/graph.rs`. */
export interface Segment {
  kind: SegmentKind;
  from: number;
  to: number;
  color: number;
  /** Part of the line from a stash to its commit. */
  stash: boolean;
}

export interface RefLabel {
  name: string;
  kind: 'local' | 'remote' | 'tag';
  current: boolean;
}

export interface Row {
  id: string;
  shortId: string;
  summary: string;
  author: string;
  email: string;
  /** Author time, seconds since the Unix epoch. */
  time: number;
  lane: number;
  color: number;
  segments: Segment[];
  refs: RefLabel[];
  isHead: boolean;
  isMerge: boolean;
  /** For a stash, its number: the 1 of `stash@{1}`. */
  stash: number | null;
}

export interface Head {
  branch: string | null;
  target: string;
}

export interface RepoSummary {
  path: string;
  name: string;
  totalRows: number;
  /** The rows that are commits, not stashes. */
  commits: number;
  maxLanes: number;
  head: Head | null;
  /** Row of the commit `HEAD` points at. */
  headRow: number | null;
}

/** Branch sidebar; see `crates/delfos-core/src/branches.rs`. */
export type FlowKind = 'main' | 'develop' | 'feature' | 'release' | 'hotfix' | 'bugfix' | 'support';

/** Row and color of a reference's commit in the graph. */
export interface Place {
  row: number;
  color: number;
}

export interface Upstream {
  name: string;
  gone: boolean;
  ahead: number;
  behind: number;
}

export interface LocalBranch {
  name: string;
  folder: string | null;
  short: string;
  flow: FlowKind | null;
  current: boolean;
  upstream: Upstream | null;
  /** Another worktree where this branch is checked out. */
  worktree: string | null;
  place: Place | null;
}

export interface RemoteBranch {
  name: string;
  short: string;
  hasLocal: boolean;
  place: Place | null;
}

export interface RemoteGroup {
  name: string;
  branches: RemoteBranch[];
}

export interface WorktreeInfo {
  path: string;
  name: string;
  branch: string | null;
  current: boolean;
  main: boolean;
  place: Place | null;
}

export interface TagInfo {
  name: string;
  annotated: boolean;
  message: string | null;
  /** `HEAD` is detached at the commit of this tag. */
  current: boolean;
  place: Place | null;
}

export interface Branches {
  detached: string | null;
  local: LocalBranch[];
  remotes: RemoteGroup[];
  worktrees: WorktreeInfo[];
  tags: TagInfo[];
  flow: { source: 'config' | 'convention' | 'none'; main: string | null; develop: string | null };
}

export interface Switched {
  /** Branch checked out now, or the tag `HEAD` is detached at. */
  name: string;
  created: boolean;
  detached: boolean;
}

/** Who and when, as recorded in a commit; see `crates/delfos-core/src/detail.rs`. */
export interface Signature {
  name: string;
  email: string;
  /** Seconds since the Unix epoch. */
  time: number;
  /** Offset from UTC of the time zone it was recorded in, in seconds (`+0100` is 3600). */
  offset: number;
}

export interface Parent {
  id: string;
  shortId: string;
  summary: string;
  /** `null` when the parent is not in the graph (a shallow clone). */
  place: Place | null;
}

/** How a file changed; `copied` only when the repository asks git to detect copies. */
export type ChangeKind = 'added' | 'modified' | 'deleted' | 'renamed' | 'copied';

/** See `crates/delfos-core/src/changes.rs`. */
export interface ChangedFile {
  kind: ChangeKind;
  /** From the root of the repository, with `/` between folders. For a deletion, where the file was. */
  path: string;
  /** Where a renamed or copied file came from. */
  from: string | null;
}

export interface Changes {
  /** Sorted by path, and at most a thousand. */
  files: ChangedFile[];
  /** How many files changed, counting those left out of `files`. */
  total: number;
}

export interface CommitDetail {
  id: string;
  shortId: string;
  summary: string;
  body: string | null;
  /** The whole message, as written. */
  message: string;
  author: Signature;
  committer: Signature;
  /** For a stash, only the commit it was saved on. */
  parents: Parent[];
  /** Files changed against the first parent; `null` when it is not in the repository (a shallow clone). */
  changes: Changes | null;
}

/** The diff of one file of a commit against its first parent; see `crates/delfos-core/src/file_diff.rs`. */
export interface FileDiff {
  /** `100644`, `100755` (executable), `120000` (link) or `160000` (submodule); `null` where the file did not exist. */
  oldMode: string | null;
  newMode: string | null;
  content: DiffContent;
}

export type DiffContent =
  /** No hunks: only the line endings changed. `added` and `removed` count the whole file. */
  | { type: 'text'; hunks: Hunk[]; added: number; removed: number; truncated: boolean }
  /** Same content: only the mode changed. */
  | { type: 'unchanged' }
  | { type: 'binary'; oldSize: number | null; newSize: number | null }
  | { type: 'tooLarge'; oldSize: number | null; newSize: number | null }
  /** The commits of the other repository it pointed to. */
  | { type: 'submodule'; old: string | null; new: string | null }
  /** Not in this (partial) clone; Delfos never fetches it. */
  | { type: 'missing' };

export type LineKind = 'context' | 'added' | 'removed';

export interface Hunk {
  oldStart: number;
  oldLines: number;
  newStart: number;
  newLines: number;
  lines: DiffLine[];
}

export interface DiffLine {
  kind: LineKind;
  /** Line number before the change; `null` for an added line. */
  old: number | null;
  /** Line number after the change; `null` for a removed line. */
  new: number | null;
  text: string;
}

/** How many commits match a search, and the one to jump to (ADR 0014). */
export interface Search {
  total: number;
  /** `null` when nothing matches. */
  hit: { row: number; /** Matches before it, from the top. */ index: number } | null;
}

export type SwitchKind = 'local' | 'remote' | 'tag';

/**
 * What a command fails with: a code and its data, which `errorText` writes in the chosen language (ADR 0015). See
 * `Error` and `SwitchError` in the core and `AppError` in `src-tauri`. The `string` details are what gitoxide or git
 * said, in English.
 */
export type AppError =
  | { code: 'discover' | 'references' | 'walk' | 'unreferenced-check' | 'git' | 'task'; detail: string }
  | { code: 'commit'; detail: { id: string; reason: string } }
  | { code: 'diff'; detail: { file: string; id: string; reason: string } }
  | { code: 'file-not-found'; detail: { file: string; id: string } }
  | { code: 'branch-not-found' | 'tag-not-found'; detail: string }
  | { code: 'in-other-worktree'; detail: { branch: string; path: string } }
  | { code: 'local-changes'; detail: string[] }
  | { code: 'would-leave-commits'; detail: number }
  | { code: 'bare' | 'git-not-found' | 'no-repository' };

// Every command says the tab it is for, by the number it has in `tabs.ts` (ADR 0017).

export const openRepo = (tab: number, path: string) => invoke<RepoSummary>('open_repo', { tab, path });
/** Forgets the repository of a tab that is closed. */
export const closeRepo = (tab: number) => invoke<void>('close_repo', { tab });
/** The repository read again, or `null` when its references have not changed since it was read (spec 0016). */
export const refresh = (tab: number) => invoke<RepoSummary | null>('refresh', { tab });
/** Row of a commit by full id, or `null` when it is no longer in the history. */
export const rowOf = (tab: number, id: string) => invoke<number | null>('row_of', { tab, id });
export const getRows = (tab: number, start: number, count: number) => invoke<Row[]>('get_rows', { tab, start, count });
export const getBranches = (tab: number) => invoke<Branches>('get_branches', { tab });
export const getCommit = (tab: number, id: string) => invoke<CommitDetail>('get_commit', { tab, id });
export const getDiff = (tab: number, id: string, path: string, from: string | null) =>
  invoke<FileDiff>('get_diff', { tab, id, path, from });
export const search = (tab: number, query: string, start: number, forward: boolean) =>
  invoke<Search>('search', { tab, query, start, forward });
export const switchBranch = (tab: number, kind: SwitchKind, name: string) =>
  invoke<Switched>('switch_branch', { tab, kind, name });
/** The repository Delfos was started with, if any. */
export const initialPath = () => invoke<string | null>('initial_path');

/** Calls `handler` each time the repository of a tab may have changed: its references, worktrees or configuration. */
export const onRepoChanged = (handler: (tab: number) => void) =>
  listen<number>('repo-changed', (e) => handler(e.payload));
/** Calls `handler` when Delfos is launched again with a path: there is only one, and it opens it. */
export const onOpenPath = (handler: (path: string) => void) => listen<string>('open-path', (e) => handler(e.payload));
