import { describe, expect, it } from 'vitest';
import {
  DEFAULT_WIDTHS,
  GRAPH,
  STEP,
  clampColumn,
  dragWidth,
  graphWidth,
  keyColumnWidth,
  lanesWidth,
  limits,
  parseWidths,
} from './columns';

describe('graphWidth', () => {
  it('fits the lanes up to 480 px without a width of its own', () => {
    expect(graphWidth(null, 3)).toBe(lanesWidth(3));
    expect(graphWidth(null, 0)).toBe(lanesWidth(1));
    expect(graphWidth(null, 60)).toBe(GRAPH.fitMax);
  });

  it('keeps a chosen width, never wider than every lane nor narrower than one', () => {
    expect(graphWidth(700, 60)).toBe(700);
    expect(graphWidth(2000, 60)).toBe(lanesWidth(60));
    expect(graphWidth(300, 3)).toBe(lanesWidth(3));
    expect(graphWidth(5, 60)).toBe(GRAPH.min);
  });
});

describe('limits and clampColumn', () => {
  it('limit the graph by its lanes and the rest by fixed bounds', () => {
    expect(limits('graph', 60)).toEqual({ min: GRAPH.min, max: lanesWidth(60) });
    expect(clampColumn('author', 10, 5)).toBe(limits('author', 5).min);
    expect(clampColumn('author', 9999, 5)).toBe(limits('author', 5).max);
    expect(clampColumn('refs', 250.6, 5)).toBe(251);
  });
});

describe('parseWidths', () => {
  it('reads remembered widths within their limits', () => {
    expect(parseWidths('{"refs":250,"graph":700,"author":10,"date":9999,"sha":100}')).toEqual({
      refs: 250,
      graph: 700,
      author: limits('author', 1).min,
      date: limits('date', 1).max,
      sha: 100,
    });
  });

  it('leaves the graph wider than one lane to be limited by the lanes of each repository', () => {
    expect(parseWidths('{"graph":3000}').graph).toBe(3000);
    expect(parseWidths('{"graph":2}').graph).toBe(GRAPH.min);
  });

  it('falls back to the defaults for what is missing or unreadable', () => {
    expect(parseWidths(null)).toEqual(DEFAULT_WIDTHS);
    expect(parseWidths('not json')).toEqual(DEFAULT_WIDTHS);
    expect(parseWidths('[1,2]')).toEqual(DEFAULT_WIDTHS);
    expect(parseWidths('{"refs":"wide","graph":"auto","sha":null}')).toEqual(DEFAULT_WIDTHS);
  });
});

describe('dragWidth', () => {
  it('follows the pointer: columns left of the message grow to the right, those on the right to the left', () => {
    expect(dragWidth('refs', 190, 40, 5)).toBe(230);
    expect(dragWidth('author', 170, -40, 5)).toBe(210);
    expect(dragWidth('sha', 80, 30, 5)).toBe(limits('sha', 5).min);
  });

  it('stops the graph at its lanes', () => {
    expect(dragWidth('graph', lanesWidth(10), 200, 10)).toBe(lanesWidth(10));
    expect(dragWidth('graph', 480, 200, 60)).toBe(680);
  });
});

describe('keyColumnWidth', () => {
  it('moves the edge with the arrows, further with Shift', () => {
    expect(keyColumnWidth('refs', 190, 'ArrowRight', false, 5)).toBe(190 + STEP);
    expect(keyColumnWidth('graph', 200, 'ArrowLeft', true, 60)).toBe(200 - 4 * STEP);
    // Left moves the edge of a column on the right of the message to the left, so it grows.
    expect(keyColumnWidth('date', 130, 'ArrowLeft', false, 5)).toBe(130 + STEP);
    expect(keyColumnWidth('date', 130, 'ArrowRight', false, 5)).toBe(130 - STEP);
  });

  it('goes to the narrowest and the widest with Home and End, and ignores other keys', () => {
    expect(keyColumnWidth('author', 170, 'Home', false, 5)).toBe(limits('author', 5).min);
    expect(keyColumnWidth('graph', 170, 'End', false, 12)).toBe(lanesWidth(12));
    expect(keyColumnWidth('author', 170, 'Enter', false, 5)).toBeNull();
  });
});
