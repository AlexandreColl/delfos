import { GRAPH_PAD, LANE_W } from './graph';

/**
 * The columns of the graph view that can change width, in CSS pixels. The message takes the room left, never less
 * than `MESSAGE_MIN`; when the others do not leave that much, the view scrolls sideways.
 */
export type Column = 'refs' | 'graph' | 'author' | 'date' | 'sha';

export const MESSAGE_MIN = 220;

/** Arrow keys on a column edge move it this much (Shift: four times as much), as on the sidebar's. */
export const STEP = 16;

/** Limits of the columns other than the graph, whose limits depend on its lanes. */
const FIXED = {
  refs: { default: 190, min: 60, max: 600 },
  author: { default: 170, min: 80, max: 480 },
  date: { default: 130, min: 70, max: 320 },
  sha: { default: 80, min: 60, max: 360 },
} as const;

/**
 * The graph: one lane at least, and never wider than all of them. Without a width of its own it fits its lanes up to
 * `fitMax`, so a repository with many branches open does not push the message out of the window.
 */
export const GRAPH = { min: LANE_W + GRAPH_PAD * 2, fitMax: 480 } as const;

/**
 * Which way each column grows as its edge with the message moves: those on the left grow to the right, those on the
 * right to the left. Moving an edge changes the column on its far side from the message, and the message makes room.
 */
export const SIDE: Record<Column, 1 | -1> = { refs: 1, graph: 1, author: -1, date: -1, sha: -1 };

/** The width of each column; `graph: null` fits the lanes. */
export interface Widths {
  refs: number;
  graph: number | null;
  author: number;
  date: number;
  sha: number;
}

export const DEFAULT_WIDTHS: Widths = {
  refs: FIXED.refs.default,
  graph: null,
  author: FIXED.author.default,
  date: FIXED.date.default,
  sha: FIXED.sha.default,
};

/** What the graph needs to show every lane. */
export const lanesWidth = (maxLanes: number) => Math.max(1, maxLanes) * LANE_W + GRAPH_PAD * 2;

/** The graph column: the chosen width, up to all the lanes; without one, the lanes up to `GRAPH.fitMax`. */
export function graphWidth(chosen: number | null, maxLanes: number): number {
  const all = lanesWidth(maxLanes);
  return chosen === null ? Math.min(GRAPH.fitMax, all) : Math.max(GRAPH.min, Math.min(all, chosen));
}

export function limits(column: Column, maxLanes: number): { min: number; max: number } {
  return column === 'graph' ? { min: GRAPH.min, max: lanesWidth(maxLanes) } : FIXED[column];
}

export function clampColumn(column: Column, width: number, maxLanes: number): number {
  const { min, max } = limits(column, maxLanes);
  return Math.round(Math.min(max, Math.max(min, width)));
}

/** The remembered widths, each within its limits; the default for any that is missing or not a number. */
export function parseWidths(stored: string | null): Widths {
  let saved: Record<string, unknown> = {};
  try {
    const value: unknown = JSON.parse(stored ?? '{}');
    if (value && typeof value === 'object') saved = value as Record<string, unknown>;
  } catch {
    // Unreadable: every column gets its default.
  }
  const width = (column: Exclude<Column, 'graph'>) => {
    const n = saved[column];
    return typeof n === 'number' && Number.isFinite(n) ? clampColumn(column, n, 1) : FIXED[column].default;
  };
  // The lanes of the repository are not known here: `graphWidth` limits the graph when it is drawn.
  const graph = saved.graph;
  return {
    refs: width('refs'),
    graph: typeof graph === 'number' && Number.isFinite(graph) ? Math.round(Math.max(GRAPH.min, graph)) : null,
    author: width('author'),
    date: width('date'),
    sha: width('sha'),
  };
}

/** Where a drag of a column's edge leaves its width: following the pointer, within its limits. */
export function dragWidth(column: Column, startWidth: number, dx: number, maxLanes: number): number {
  return clampColumn(column, startWidth + dx * SIDE[column], maxLanes);
}

/**
 * The width after a key press on a column's edge (the WAI-ARIA window splitter pattern): the arrows move the edge, so
 * Left widens a column on the right of the message, and Home and End go to the narrowest and the widest. `null` for any
 * other key.
 */
export function keyColumnWidth(
  column: Column,
  width: number,
  key: string,
  shift: boolean,
  maxLanes: number,
): number | null {
  const step = shift ? STEP * 4 : STEP;
  switch (key) {
    case 'ArrowLeft':
      return clampColumn(column, width - step * SIDE[column], maxLanes);
    case 'ArrowRight':
      return clampColumn(column, width + step * SIDE[column], maxLanes);
    case 'Home':
      return limits(column, maxLanes).min;
    case 'End':
      return limits(column, maxLanes).max;
    default:
      return null;
  }
}
