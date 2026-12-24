import { describe, expect, it } from 'vitest';
import { SIDEBAR, clampWidth, dragTo, keyWidth, maxWidth, parseWidth } from './layout.svelte';

describe('maxWidth', () => {
  it('leaves room for the graph and never goes past the absolute limits', () => {
    expect(maxWidth(1920)).toBe(SIDEBAR.max);
    expect(maxWidth(800)).toBe(800 - SIDEBAR.graphMin);
    expect(maxWidth(400)).toBe(SIDEBAR.min);
  });
});

describe('clampWidth', () => {
  it('keeps the width between the minimum and what the window allows', () => {
    expect(clampWidth(100, 1280)).toBe(SIDEBAR.min);
    expect(clampWidth(300.4, 1280)).toBe(300);
    expect(clampWidth(900, 1280)).toBe(SIDEBAR.max);
    expect(clampWidth(500, 720)).toBe(720 - SIDEBAR.graphMin);
  });
});

describe('parseWidth', () => {
  it('reads a remembered width within the limits', () => {
    expect(parseWidth('320')).toBe(320);
    expect(parseWidth('20')).toBe(SIDEBAR.min);
    expect(parseWidth('9999')).toBe(SIDEBAR.max);
  });
  it('falls back to the default when there is nothing usable', () => {
    expect(parseWidth(null)).toBe(SIDEBAR.default);
    expect(parseWidth('wide')).toBe(SIDEBAR.default);
  });
});

describe('dragTo', () => {
  it('follows the pointer within the limits', () => {
    expect(dragTo(260, 40, 1280)).toEqual({ collapsed: false, width: 300 });
    expect(dragTo(260, -100, 1280)).toEqual({ collapsed: false, width: SIDEBAR.min });
    expect(dragTo(260, 1000, 1280)).toEqual({ collapsed: false, width: SIDEBAR.max });
  });
  it('collapses when dragged almost to the edge, and comes back when dragged out again', () => {
    expect(dragTo(260, -150, 1280)).toEqual({ collapsed: true });
    expect(dragTo(260, -130, 1280)).toEqual({ collapsed: false, width: SIDEBAR.min });
  });
});

describe('keyWidth', () => {
  it('moves with the arrows, further with Shift', () => {
    expect(keyWidth(260, 'ArrowRight', false, 1280)).toBe(260 + SIDEBAR.step);
    expect(keyWidth(260, 'ArrowLeft', true, 1280)).toBe(260 - 4 * SIDEBAR.step);
    expect(keyWidth(SIDEBAR.min, 'ArrowLeft', false, 1280)).toBe(SIDEBAR.min);
  });
  it('jumps to the limits with Home and End, and ignores other keys', () => {
    expect(keyWidth(260, 'Home', false, 1280)).toBe(SIDEBAR.min);
    expect(keyWidth(260, 'End', false, 800)).toBe(800 - SIDEBAR.graphMin);
    expect(keyWidth(260, 'End', false, 1920)).toBe(SIDEBAR.max);
    expect(keyWidth(260, 'a', false, 1280)).toBeNull();
  });
});
