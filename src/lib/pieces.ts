/** Body-only crops of the snake artwork (2400 x 720), never the head. Pages pick different ones. */
export const BODY_PARTS = [
  { x: 1520, y: 110 },
  { x: 1700, y: 300 },
  { x: 1450, y: 430 },
  { x: 1900, y: 420 },
  { x: 1650, y: 120 },
];

export function partFor(path: string, shift = 0) {
  let h = 0;
  for (const c of path) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return BODY_PARTS[(h + shift) % BODY_PARTS.length];
}
