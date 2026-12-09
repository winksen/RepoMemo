/** The geometry shared by the donut and trend blocks: percent text, rounded ring slices and rounded bars. */

/** A part of the whole as a percent: under 1 is said as such, so a small workspace is never shown as nothing. */
export function percentText(value: number, total: number): string {
  if (!total || !value) return "0%";
  const percent = (value / total) * 100;
  return percent < 1 ? "<1%" : `${Math.round(percent)}%`;
}

/** The middle of the ring, its thickness, and how far a slice in focus grows on each side. */
export const RADIUS = 60;
export const STROKE = 20;
export const FOCUS = 2;
/** The space between two slices, as an angle. */
export const GAP_ANGLE = 0.045;
/** The rounding of a slice's corners. */
const CORNER = 4;

const polar = (cx: number, cy: number, radius: number, angle: number): [number, number] => [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];

/**
 * A slice of a ring with rounded corners, from angle `from` to angle `to` (clockwise, in radians). Each corner is an arc of
 * a circle that touches the straight side and the curved one, so the slice stays one shape however thin it is: the rounding
 * shrinks for a slice too narrow to take it.
 */
export function slicePath(cx: number, cy: number, inner: number, outer: number, from: number, to: number): string {
  const rounding = Math.max(0, Math.min(CORNER, (outer - inner) / 2 - 0.1, ((to - from) * inner) / 2 - 0.1));
  const outerTurn = Math.asin(rounding / (outer - rounding));
  const innerTurn = Math.asin(rounding / (inner + rounding));
  const outerEdge = (outer - rounding) * Math.cos(outerTurn);
  const innerEdge = (inner + rounding) * Math.cos(innerTurn);
  const point = ([x, y]: [number, number]) => `${x.toFixed(2)},${y.toFixed(2)}`;
  const corner = `A${rounding.toFixed(2)},${rounding.toFixed(2)} 0 0 1 `;
  const wide = to - outerTurn - (from + outerTurn) > Math.PI ? 1 : 0;
  const narrow = to - innerTurn - (from + innerTurn) > Math.PI ? 1 : 0;
  return [
    `M${point(polar(cx, cy, outerEdge, from))}`,
    `${corner}${point(polar(cx, cy, outer, from + outerTurn))}`,
    `A${outer},${outer} 0 ${wide} 1 ${point(polar(cx, cy, outer, to - outerTurn))}`,
    `${corner}${point(polar(cx, cy, outerEdge, to))}`,
    `L${point(polar(cx, cy, innerEdge, to))}`,
    `${corner}${point(polar(cx, cy, inner, to - innerTurn))}`,
    `A${inner},${inner} 0 ${narrow} 0 ${point(polar(cx, cy, inner, from + innerTurn))}`,
    `${corner}${point(polar(cx, cy, innerEdge, from))}`,
    "Z",
  ].join(" ");
}

/** A bar with its top corners rounded. */
export function barPath(x: number, y: number, width: number, height: number, rounding: number): string {
  const radius = Math.min(rounding, width / 2, height);
  return `M${x},${y + height} V${y + radius} Q${x},${y} ${x + radius},${y} H${x + width - radius} Q${x + width},${y} ${x + width},${y + radius} V${y + height} Z`;
}

