/**
 * Body-only crops of the snake artwork (2400 x 720), never the head, always clear of the
 * artwork's own right edge (x + width / zoom < 2400).
 * - ARCS: the top of a loop, shown rising from the bottom edge of a page.
 * - UNDERSIDES: the lower outline of a tube, hanging from the top-right corner.
 */
export const ARCS = [
  { x: 1520, y: 110 },
  { x: 1580, y: 112 },
  { x: 1640, y: 118 },
];
export const UNDERSIDES = [
  { x: 1450, y: 430 },
  { x: 1500, y: 445 },
  { x: 1400, y: 425 },
];

function pick<T>(list: T[], path: string, shift: number): T {
  let h = 0;
  for (const c of path) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return list[(h + shift) % list.length];
}
export const arcFor = (path: string) => pick(ARCS, path, 0);
export const undersideFor = (path: string) => pick(UNDERSIDES, path, 1);
