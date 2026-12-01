/** Branch colors, indexed by the color id computed in the core. */
export const PALETTE = [
  '#2ec4d6',
  '#4f8cff',
  '#b86bff',
  '#ff5fa2',
  '#ff6b5a',
  '#ffa24c',
  '#e8c547',
  '#7dd65a',
  '#3fd6a4',
  '#8f9bff',
];

export const laneColor = (color: number) => PALETTE[color % PALETTE.length];

/** Stable color for a string (used for author avatars). */
export function hashColor(text: string): string {
  let h = 0;
  for (let i = 0; i < text.length; i++) h = (h * 31 + text.charCodeAt(i)) | 0;
  return PALETTE[Math.abs(h) % PALETTE.length];
}
