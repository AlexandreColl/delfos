import { parseWidths } from './columns';
import * as storage from './storage';

/** Width limits of the branch sidebar, in CSS pixels. */
export const SIDEBAR = {
  /** Width on first start, and after a double click on the splitter. */
  default: 260,
  min: 180,
  max: 560,
  /** Dragging the splitter further left than this collapses the sidebar. */
  collapseBelow: 120,
  /** Room always left to the graph, so a wide sidebar never hides it. */
  graphMin: 360,
  /** Arrow keys on the splitter move it this much (Shift: four times as much). */
  step: 16,
} as const;

/** Widest the sidebar can be in a window this wide. Never below `SIDEBAR.min`. */
export function maxWidth(windowWidth: number): number {
  return Math.max(SIDEBAR.min, Math.min(SIDEBAR.max, windowWidth - SIDEBAR.graphMin));
}

export function clampWidth(width: number, windowWidth: number): number {
  return Math.round(Math.min(maxWidth(windowWidth), Math.max(SIDEBAR.min, width)));
}

/** The remembered width, or the default when there is none or it is not a number. */
export function parseWidth(stored: string | null): number {
  const n = stored === null ? NaN : Number(stored);
  return Number.isFinite(n) ? Math.round(Math.min(SIDEBAR.max, Math.max(SIDEBAR.min, n))) : SIDEBAR.default;
}

/** Where a drag of the splitter leaves the sidebar: collapsed, or at a width within limits. */
export function dragTo(
  startWidth: number,
  dx: number,
  windowWidth: number,
): { collapsed: true } | { collapsed: false; width: number } {
  const width = startWidth + dx;
  if (width < SIDEBAR.collapseBelow) return { collapsed: true };
  return { collapsed: false, width: clampWidth(width, windowWidth) };
}

/**
 * The width after a key press on the splitter (the WAI-ARIA window splitter pattern): arrows move it,
 * Home and End go to the limits. `null` for any other key.
 */
export function keyWidth(width: number, key: string, shift: boolean, windowWidth: number): number | null {
  const step = shift ? SIDEBAR.step * 4 : SIDEBAR.step;
  switch (key) {
    case 'ArrowLeft':
      return clampWidth(width - step, windowWidth);
    case 'ArrowRight':
      return clampWidth(width + step, windowWidth);
    case 'Home':
      return SIDEBAR.min;
    case 'End':
      return maxWidth(windowWidth);
    default:
      return null;
  }
}

const SIDEBAR_WIDTH_KEY = 'delfos.sidebarWidth';
const SIDEBAR_COLLAPSED_KEY = 'delfos.sidebarCollapsed';
const COLUMNS_KEY = 'delfos.columns';

/** The widths on screen: the same in every tab (spec 0017), and remembered between sessions. */
export const layout = $state({
  sidebarWidth: parseWidth(storage.load(SIDEBAR_WIDTH_KEY)),
  sidebarCollapsed: storage.load(SIDEBAR_COLLAPSED_KEY) === '1',
  columns: parseWidths(storage.load(COLUMNS_KEY)),
});

export function setSidebarCollapsed(value: boolean) {
  layout.sidebarCollapsed = value;
  storage.save(SIDEBAR_COLLAPSED_KEY, value ? '1' : '0');
}

export function setSidebarWidth(value: number) {
  layout.sidebarWidth = value;
  storage.save(SIDEBAR_WIDTH_KEY, String(value));
}

/** Remembers the widths of the columns: at the end of a drag, not at each step. */
export const saveColumns = () => storage.save(COLUMNS_KEY, JSON.stringify(layout.columns));
