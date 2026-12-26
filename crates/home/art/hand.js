import { getStroke } from "perfect-freehand";

const marker = { size: 5.5, thinning: 0.6, smoothing: 0.6, streamline: 0.35, simulatePressure: true };

/** Catmull-Rom through control points, denser where the hand slows at a turn. */
export function spline(ctrl, per = 10) {
  if (ctrl.length < 2) return ctrl;
  const pts = [];
  const at = (i) => ctrl[Math.max(0, Math.min(ctrl.length - 1, i))];
  for (let i = 0; i < ctrl.length - 1; i++) {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    for (let s = 0; s < per; s++) {
      const t = s / per;
      const ease = t * t * (3 - 2 * t);
      const u = (t + ease) / 2;
      const f = (a, b, c, d) =>
        0.5 * (2 * b + (-a + c) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (-a + 3 * b - 3 * c + d) * u * u * u);
      pts.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
    }
  }
  pts.push(ctrl.at(-1));
  return pts;
}

/** The same line without the points that say nothing: those nearer than `slack` to the line between the others. */
function lean(points, slack) {
  if (points.length < 3) return points;
  const [[ax, ay], [bx, by]] = [points[0], points.at(-1)];
  const long = Math.hypot(bx - ax, by - ay) || 1;
  const off = ([x, y]) => Math.abs((bx - ax) * (ay - y) - (ax - x) * (by - ay)) / long;
  let far = 0;
  for (let i = 1; i < points.length - 1; i++) if (off(points[i]) > off(points[far])) far = i;
  if (off(points[far]) <= slack) return [points[0], points.at(-1)];
  return [...lean(points.slice(0, far + 1), slack).slice(0, -1), ...lean(points.slice(far), slack)];
}

/** An outline path for one marker stroke, with no more points than `slack` asks for. */
export function ink(points, { slack = 0, ...options } = {}) {
  const drawn = getStroke(points, { ...marker, ...options });
  const half = Math.floor(drawn.length / 2);
  // Round and back again: each half is a line of its own.
  const outline = slack ? [...lean(drawn.slice(0, half), slack), ...lean(drawn.slice(half), slack)] : drawn;
  if (!outline.length) return "";
  // What is left of it is where the line turns: rounded off again, it would cut its corners.
  if (slack) return `M${outline.map((at) => at.map((n) => n.toFixed(1)).join(" ")).join(" L")} Z`;
  const [first, ...rest] = outline;
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  let d = `M${first[0].toFixed(1)} ${first[1].toFixed(1)}`;
  rest.forEach((p, i) => {
    const m = mid(p, rest[i + 1] ?? first);
    d += ` Q${p[0].toFixed(1)} ${p[1].toFixed(1)} ${m[0].toFixed(1)} ${m[1].toFixed(1)}`;
  });
  return d + " Z";
}

/** A loop drawn in one go that overshoots where it started, like a hand closing a circle. */
export function loop([cx, cy], [rx, ry], { from = -100, sweep = 385, wobble = 0.05, lumps = 3 } = {}) {
  return Array.from({ length: 9 }, (_, i) => {
    const deg = from + (sweep * i) / 8;
    const a = (deg * Math.PI) / 180;
    const k = 1 + wobble * Math.sin(lumps * a + 0.7);
    return [cx + Math.cos(a) * rx * k, cy + Math.sin(a) * ry * k];
  });
}

/** A back-and-forth colouring scribble across a box, rotated, overshooting its edges. */
export function scribble([x, y, w, h], { turns = 6, angle = 0, over = 0.12 } = {}) {
  const c = [x + w / 2, y + h / 2];
  const rad = (angle * Math.PI) / 180;
  const rot = ([px, py]) => {
    const dx = px - c[0];
    const dy = py - c[1];
    return [c[0] + dx * Math.cos(rad) - dy * Math.sin(rad), c[1] + dx * Math.sin(rad) + dy * Math.cos(rad)];
  };
  const pts = [];
  for (let i = 0; i <= turns; i++) {
    const t = i / turns;
    const yy = y - h * over * 0.5 + t * h * (1 + over);
    const left = x - w * over * (i % 3 === 0 ? 1 : 0.4);
    const right = x + w + w * over * (i % 2 ? 0.7 : 0.2);
    pts.push(rot(i % 2 ? [right, yy] : [left, yy]));
  }
  return pts;
}

/** A plain centre line through points, for colouring that is stroked rather than outlined. */
export function smear(points) {
  return "M" + points.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join(" L");
}
