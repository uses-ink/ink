import { ink, loop, smear, spline } from "./hand.js";

const bone = { spine: 64, neck: 27, upper: 29, fore: 27, thigh: 36, shin: 35, shoulder: 15 };
const hip = [80, 140];
const calm = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)");

/** Angles in degrees. 0 points down, 90 right, 180 up. Arms are measured from the torso, legs from the world. */
export const poses = {
  stand: { lean: 0, tilt: 0, lift: 0, arms: [[-32, -16], [34, 14]], legs: [[-11, -8], [11, 8]], grip: 75, mouth: 1, look: 0, prop: 0 },
  hold: { lean: 0, tilt: 3, lift: 0, arms: [[-22, -10], [42, 118]], legs: [[-11, -8], [11, 8]], grip: 150, mouth: 1, look: 0.3, prop: 1 },
  wave: { lean: -3, tilt: -6, lift: 0, arms: [[-100, -168], [30, 60]], legs: [[-11, -8], [11, 8]], grip: 170, mouth: 1.4, look: 0, prop: 0 },
  cheer: { lean: 0, tilt: 0, lift: 0, arms: [[-128, -150], [128, 150]], legs: [[-16, -12], [16, 12]], grip: -40, mouth: 2, look: 0, prop: 0 },
  think: { lean: -2, tilt: 8, lift: 0, arms: [[-30, 20], [20, 168]], legs: [[-11, -8], [11, 8]], grip: 215, mouth: 0, look: -0.6, prop: 1 },
  send: { lean: 4, tilt: 4, lift: 0, arms: [[-30, -18], [86, 94]], legs: [[84, 4], [70, -6]], grip: 175, mouth: 1.4, look: 1, prop: 0 },
  sit: { lean: -4, tilt: 2, lift: 0, arms: [[-30, -18], [40, 110]], legs: [[84, 4], [70, -6]], grip: 150, mouth: 1, look: 0.4, prop: 1 },
};

const ease = (t) => 1 - Math.pow(1 - t, 3);
const back = (t) => 1 + 2.2 * Math.pow(t - 1, 3) + 1.2 * Math.pow(t - 1, 2);

function mix(a, b, t) {
  if (Array.isArray(a)) return a.map((v, i) => mix(v, b[i], t));
  if (typeof a === "object") return Object.fromEntries(Object.keys(a).map((k) => [k, mix(a[k], b[k], t)]));
  return a + (b - a) * t;
}

const vec = (deg) => [Math.sin((deg * Math.PI) / 180), Math.cos((deg * Math.PI) / 180)];
const step = (p, deg, len) => {
  const v = vec(deg);
  return [p[0] + v[0] * len, p[1] + v[1] * len];
};

function noise(frame, key) {
  const x = Math.sin(frame * 12.9898 + key * 78.233) * 43758.5453;
  return x - Math.floor(x) - 0.5;
}

/** Where every joint is for a pose. */
function joints(p) {
  const root = [hip[0], hip[1] - p.lift];
  const neck = step(root, 180 - p.lean, bone.spine);
  const head = step(neck, 180 - p.lean - p.tilt * 0.3, bone.neck);
  const shoulder = step(neck, -p.lean, bone.shoulder);
  const arm = ([upper, fore]) => {
    const elbow = step(shoulder, upper - p.lean, bone.upper);
    return [shoulder, elbow, step(elbow, fore - p.lean, bone.fore)];
  };
  const leg = ([thigh, shin]) => {
    const knee = step(root, thigh, bone.thigh);
    return [root, knee, step(knee, shin, bone.shin)];
  };
  return { root, neck, head, arms: p.arms.map(arm), legs: p.legs.map(leg) };
}

function turn([x, y], deg, [cx, cy]) {
  const a = (deg * Math.PI) / 180;
  return [cx + x * Math.cos(a) - y * Math.sin(a), cy + x * Math.sin(a) + y * Math.cos(a)];
}

/** The strokes for one frame: props in colour first, ink on top. */
function frame(p, { boil, blink, sway, ground = true }) {
  const j = joints(p);
  const shake = (pt, key) => [pt[0] + noise(boil, key) * 1.4, pt[1] + noise(boil, key + 50) * 1.4];
  const rot = p.lean + p.tilt;
  const face = (pt) => turn(pt, rot, j.head);
  const look = p.look * 2.5;
  const out = [];
  const line = (pts, size, part = "body") => out.push({ d: ink(pts, size ? { size } : {}), tone: "ink", part });

  const hand = j.arms[1][2];
  const pencil = (deg) => {
    const v = vec(deg);
    const n = [-v[1], v[0]];
    const at = ([a, u]) => [hand[0] + v[0] * (a - 13) + n[0] * u, hand[1] + v[1] * (a - 13) + n[1] * u];
    const off = ([a, u]) => at([a + 1.2, u + 1.4]);
    out.push({ d: smear([[9, -4], [44, -4], [44, 4], [9, 4]].map(off)) + " Z", tone: "sun" });
    out.push({ d: smear([[1.5, -4], [9, -4], [9, 4], [1.5, 4], [0, 0]].map(off)) + " Z", tone: "bubble" });
    return () => {
      out.push({ d: smear([[51.5, -1.3], [55, 0], [51.5, 1.3]].map(at)) + " Z", tone: "ink" });
      line(spline([[44, -4], [9, -4], [2, -4], [0, 0], [2, 4], [9, 4], [44, 4], [55, 0], [44, -4], [41, -4.3]].map(at), 4), 2.6);
      line([[9, -4], [9.3, 4]].map(at), 2.6);
      line([[44, -4], [44.2, 4]].map(at), 2.6);
    };
  };
  const tool = p.prop > 0.5 ? pencil(p.arms[1][1] - p.lean + p.grip) : () => {};

  if (ground) {
    const floor = p.legs.some(([t]) => Math.abs(t) > 45)
      ? [[10, hip[1] + 2], [60, hip[1] + 3], [102, hip[1] + 2]]
      : [[22, 214], [80, 216.5], [140, 214]];
    out.unshift({ d: ink(spline(floor.map((pt, i) => shake(pt, 90 + i)), 8), { size: 6, thinning: 0.3 }), tone: "bubble", part: "ground" });
  }

  const from = -100 + noise(boil, 1) * 16;
  line(spline(loop([0, 0], [23, 24], { from, sweep: 385 }).map((pt) => face(pt)), 6), 0, "head");
  const q = (x, y, k = 0) => face([x + sway * k, y]).map((n) => n.toFixed(1)).join(" ");
  out.push({
    d: `M${q(-6, -21.5)} C${q(-7, -29, 0.4)} ${q(-1, -35, 0.8)} ${q(6, -35, 1)} C${q(11, -35, 1)} ${q(13, -31, 1)} ${q(10.5, -28.5, 0.8)} C${q(8.5, -27, 0.5)} ${q(6.5, -26, 0.3)} ${q(6, -22.5)} Z`,
    tone: "ink",
    part: "head",
  });
  const eye = (x, y) =>
    blink
      ? line([face([x - 2.6 + look, y]), face([x + 2.6 + look, y])], 3, "head")
      : line([face([x + look, y - 1]), face([x + look + 0.5, y + 0.4])], 0, "head");
  eye(-8.5, -1);
  eye(8.5, -2);
  const m = p.mouth;
  line(spline([face([-9 + look, 8]), face([-1 + look, 8 + 5.5 * m]), face([8 + look, 7.5])], 8), 3.4, "head");

  line(spline([shake(j.root, 3), shake(step(j.root, 180 - p.lean * 0.6, bone.spine / 2), 4), shake(j.neck, 5)]));
  for (const [i, chain] of [...j.legs, ...j.arms].entries()) line(spline(chain.map((pt, k) => shake(pt, 10 + i * 3 + k))));
  tool();
  return out;
}

/** One rigged little guy living in an svg. */
export class Rig {
  constructor(svg, { pose = "stand", ground = true } = {}) {
    this.svg = svg;
    this.ground = ground;
    this.now = structuredClone(poses[pose]);
    this.from = this.now;
    this.goal = this.now;
    this.start = 0;
    this.span = 0;
    this.curve = ease;
    this.extra = null;
    this.sway = 0;
    this.speed = 0;
    this.gaze = 0;
    this.eyes = 0;
    this.blinkAt = performance.now() + 2000;
    this.last = null;
    svg.setAttribute("viewBox", "0 0 160 220");
    svg.setAttribute("aria-hidden", "true");
    svg.innerHTML = "<g></g>";
    this.layer = svg.firstChild;
    this.tick = this.tick.bind(this);
    this.waiting = false;
    this.seen = true;
    // Out of sight he costs nothing.
    new IntersectionObserver(([{ isIntersecting }]) => {
      this.seen = isIntersecting;
      this.wake();
    }).observe(svg);
    calm.addEventListener("change", () => this.wake());
    this.wake();
  }

  /** Draws him once more, unless that is already coming. */
  wake() {
    if (this.waiting) return;
    this.waiting = true;
    requestAnimationFrame(this.tick);
  }

  /** Move to a named pose over `ms`; `bouncy` overshoots a little on arrival. */
  pose(name, ms = 380, bouncy = false) {
    this.from = structuredClone(this.now);
    this.goal = structuredClone(typeof name === "string" ? poses[name] : name);
    this.start = performance.now();
    this.span = calm.matches ? 0 : ms;
    this.curve = bouncy ? back : ease;
    this.wake();
    return this;
  }

  /** Look after something `x` pixels from the left of the window; from far away he hardly turns. */
  watch(x) {
    const { left, width } = this.svg.getBoundingClientRect();
    // On a narrow screen some of him are not there at all.
    if (!width) return;
    const flipped = this.svg.getScreenCTM().a < 0 ? -1 : 1;
    this.gaze = flipped * Math.max(-1.4, Math.min(1.4, (x - left - width / 2) / 240));
  }

  /** Wave the raised hand a few times, keeping his legs where they are, then go back. */
  wave() {
    if (this.extra || calm.matches) return;
    const base = structuredClone(this.goal);
    this.pose({ ...poses.wave, legs: base.legs, lift: base.lift, prop: base.prop }, 300);
    const begin = performance.now() + 300;
    this.extra = (t, p) => {
      const k = (t - begin) / 1000;
      if (k < 0) return p;
      if (k > 1.2) {
        this.extra = null;
        this.pose(base, 420);
        return p;
      }
      const swing = Math.sin(k * Math.PI * 5) * 26 * (1 - k / 1.4);
      return { ...p, arms: [[p.arms[0][0], p.arms[0][1] + swing], p.arms[1]] };
    };
  }

  /** Both arms up, a hop if he is standing, then back to what he was doing. */
  cheer() {
    if (this.extra || calm.matches) return;
    const base = structuredClone(this.goal);
    const seated = base.legs.some(([t]) => Math.abs(t) > 45);
    this.pose({ ...poses.cheer, legs: seated ? base.legs : poses.cheer.legs, prop: base.prop }, 260, true);
    const begin = performance.now();
    this.extra = (t, p) => {
      const k = (t - begin) / 700;
      if (k > 1) {
        this.extra = null;
        this.pose(base, 480);
        return p;
      }
      return seated ? p : { ...p, lift: Math.sin(k * Math.PI) * 14 };
    };
  }

  tick(t) {
    this.waiting = false;
    const k = this.span ? Math.min(1, (t - this.start) / this.span) : 1;
    let p = mix(this.from, this.goal, this.curve(k));
    const quiet = calm.matches;
    if (!quiet) {
      // He breathes as often as he boils: any finer would redraw him sixty times a second for nothing.
      const breath = Math.sin((Math.floor(t / 125) * 125) / 900);
      const turn = this.gaze - this.eyes;
      this.eyes = Math.abs(turn) < 0.01 ? this.gaze : this.eyes + turn * 0.12;
      const look = Math.max(-1.4, Math.min(1.4, p.look * (1 - Math.min(1, Math.abs(this.eyes))) + this.eyes));
      p = { ...p, look, tilt: p.tilt + this.eyes * 3 };
      p = { ...p, lean: p.lean + breath * 0.8, arms: p.arms.map(([u, f], i) => [u + breath * (i ? 1.5 : -1.5), f]) };
      if (this.extra) p = this.extra(t, p);
    }
    this.now = mix(this.from, this.goal, this.curve(k));
    const headX = joints(p).head[0];
    const dt = this.last === null ? 16 : Math.min(48, t - this.last.t);
    const velocity = this.last === null ? 0 : (headX - this.last.x) / dt;
    this.last = { t, x: headX };
    this.speed += (-velocity * 60 - this.sway) * 0.18 - this.speed * 0.25;
    this.sway += this.speed;
    if (t > this.blinkAt + 130) this.blinkAt = t + 2200 + Math.random() * 3000;
    const blink = !quiet && t > this.blinkAt;
    const boil = quiet ? 0 : Math.floor(t / 125);
    const key = JSON.stringify([p, blink, boil, Math.round(this.sway)]);
    if (key !== this.drawn) {
      this.drawn = key;
      this.layer.innerHTML = frame(p, { boil, blink, sway: quiet ? 0 : this.sway, ground: this.ground })
        .map((s) => `<path d="${s.d}" fill="var(--${s.tone})"/>`)
        .join("");
    }
    // Held still for good, nothing is left to wait for.
    if (this.seen && !quiet) this.wake();
  }
}

/** Wakes the guy in an svg; its attributes say in which pose, and whether he stands on nothing. */
export function rig(svg) {
  return new Rig(svg, { pose: svg.dataset.rig, ground: svg.dataset.ground !== "none" });
}

/** A pose as strokes on its own, or one part of it: what a page shows before, or without, the script. */
export function still(name, only) {
  const p = poses[name];
  const strokes = frame(p, { boil: 0, blink: false, sway: 0 });
  const [x, y] = joints(p).head;
  const box = only === "head" ? [Math.round(x) - 30, Math.round(y) - 50, 60, 80] : [0, 0, 160, 220];
  const kept = strokes.filter((stroke) => !only || stroke.part === only);
  return { box, grain: false, strokes: kept.map(({ d, tone, part }) => ({ d, tone, width: null, part })) };
}
