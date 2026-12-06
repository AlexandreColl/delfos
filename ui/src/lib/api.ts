import { invoke } from '@tauri-apps/api/core';

export type SegmentKind = 'top' | 'bottom' | 'pass';

/** A piece of graph edge inside one row; see `crates/delfos-core/src/graph.rs`. */
export interface Segment {
  kind: SegmentKind;
  from: number;
  to: number;
  color: number;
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
}

export interface Head {
  branch: string | null;
  target: string;
}

export interface RepoSummary {
  path: string;
  name: string;
  totalRows: number;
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
  parents: Parent[];
  /** Files changed against the first parent; `null` when it is not in the repository (a shallow clone). */
  changes: Changes | null;
}

export type SwitchKind = 'local' | 'remote' | 'tag';

export const openRepo = (path: string) => invoke<RepoSummary>('open_repo', { path });
export const getRows = (start: number, count: number) => invoke<Row[]>('get_rows', { start, count });
export const getBranches = () => invoke<Branches>('get_branches');
export const getCommit = (id: string) => invoke<CommitDetail>('get_commit', { id });
export const switchBranch = (kind: SwitchKind, name: string) => invoke<Switched>('switch_branch', { kind, name });
export const initialPath = () => invoke<string | null>('initial_path');
