import type { Row } from './api';
import { laneColor } from './palette';

export const ROW_H = 28;
export const LANE_W = 16;
export const GRAPH_PAD = 10;
const NODE_R = 6;
const MERGE_R = 4;
const BEND_R = ROW_H * 0.4;

export const laneX = (lane: number) => GRAPH_PAD + lane * LANE_W + LANE_W / 2;

export interface GraphRow {
  index: number;
  row: Row | undefined;
}

/**
 * Paints the graph for a contiguous window of rows. The canvas is positioned by the caller at
 * the first row of the window, so row `k` of `rows` is drawn at `y = k * ROW_H`.
 */
export function drawGraph(canvas: HTMLCanvasElement, rows: GraphRow[], width: number, background: string) {
  const dpr = window.devicePixelRatio || 1;
  const height = rows.length * ROW_H;
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  canvas.style.width = `${width}px`;
  canvas.style.height = `${height}px`;

  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.scale(dpr, dpr);
  ctx.lineWidth = 2;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  // Edges first, so nodes are painted on top of them.
  rows.forEach(({ row }, k) => {
    if (!row) return;
    const top = k * ROW_H;
    const mid = top + ROW_H / 2;
    const bottom = top + ROW_H;

    for (const s of row.segments) {
      const xf = laneX(s.from);
      const xt = laneX(s.to);
      const bend = Math.min(BEND_R, Math.abs(xt - xf));
      ctx.strokeStyle = laneColor(s.color);
      ctx.beginPath();
      if (s.kind === 'pass') {
        ctx.moveTo(xf, top);
        ctx.lineTo(xf, bottom);
      } else if (s.kind === 'top') {
        // Down along the incoming lane, then a rounded elbow into the node.
        ctx.moveTo(xf, top);
        if (xf !== xt) ctx.arcTo(xf, mid, xt, mid, bend);
        ctx.lineTo(xt, mid);
      } else {
        // Out of the node sideways, then a rounded elbow down the outgoing lane.
        ctx.moveTo(xf, mid);
        if (xf !== xt) ctx.arcTo(xt, mid, xt, bottom, bend);
        ctx.lineTo(xt, bottom);
      }
      ctx.stroke();
    }
  });

  rows.forEach(({ row }, k) => {
    if (!row) return;
    const x = laneX(row.lane);
    const y = k * ROW_H + ROW_H / 2;
    const color = laneColor(row.color);

    // Connector from the ref labels column to the node.
    if (row.refs.length > 0) {
      ctx.save();
      ctx.globalAlpha = 0.5;
      ctx.lineWidth = 1.5;
      ctx.setLineDash([3, 3]);
      ctx.strokeStyle = color;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(x - NODE_R - 2, y);
      ctx.stroke();
      ctx.restore();
    }

    ctx.beginPath();
    ctx.arc(x, y, row.isMerge ? MERGE_R : NODE_R, 0, Math.PI * 2);
    ctx.fillStyle = color;
    ctx.fill();
    ctx.lineWidth = 2;
    ctx.strokeStyle = background;
    ctx.stroke();

    if (row.isHead) {
      ctx.beginPath();
      ctx.arc(x, y, NODE_R + 3.5, 0, Math.PI * 2);
      ctx.strokeStyle = color;
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }
  });
}
