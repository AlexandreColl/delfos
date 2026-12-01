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
}

export const openRepo = (path: string) => invoke<RepoSummary>('open_repo', { path });
export const getRows = (start: number, count: number) => invoke<Row[]>('get_rows', { start, count });
export const initialPath = () => invoke<string | null>('initial_path');
