import { ink, loop, spline } from "./hand.js";

function dice(seed) {
  let t = seed * 2654435761;
  return () => {
    t = (t + 0x6d2b79f5) | 0;
    let r = Math.imul(t ^ (t >>> 15), 1 | t);
    r = (r + Math.imul(r ^ (r >>> 7), 61 | r)) ^ r;
    return ((r ^ (r >>> 14)) >>> 0) / 4294967296;
  };
}

function wobble(points, amount, seed) {
  const roll = dice(seed);
  return points.map(([x, y]) => [x + (roll() - 0.5) * amount, y + (roll() - 0.5) * amount]);
}

/** Whether a stroke is one of an icon, and not the side of a box. */
const small = (points) => points.length <= 9;

/** What the little guy's marker leaves when it goes through these points and is never lifted. */
const stroke = ({ rc, pen, tone }, points, size = 3.3, color = "ink") =>
  // A small thing is looked at closely, and has few points anyway.
  rc.path(ink(spline(points, small(points) ? 6 : 3), { size, thinning: 0.55, streamline: 0.2, slack: small(points) ? 0.07 : 0.12 }), {
    ...pen, roughness: 0, stroke: "none", fill: tone(color), fillStyle: "solid",
  });

/** The points of a side as a hand draws it: nearly straight, and slower at the corners. */
function side([ax, ay], [bx, by], amount, roll) {
  const long = Math.hypot(bx - ax, by - ay);
  const [ux, uy] = [(bx - ax) / long, (by - ay) / long];
  const stops = Math.max(1, Math.round(long / 85));
  const near = Math.min(5, long / 8);
  const at = (far, off) => [ax + ux * far - uy * off, ay + uy * far + ux * off];
  const inner = Array.from({ length: stops }, (_, i) => at((long * (i + 0.7 + roll() * 0.6)) / (stops + 1), (roll() - 0.5) * 2 * amount));
  return [at(near, 0), ...inner, at(long - near, 0)];
}

/** A box in two strokes, each round one corner: where they meet they run on a little past each other. */
function box(what, fill) {
  const { rc, pen, tone, w, h } = what;
  const roll = dice(pen.seed);
  const amount = Math.min(2.6, Math.min(w, h) * 0.03);
  const inset = 4;
  const off = () => (roll() - 0.5) * 2 * amount;
  const [a, b, c, d] = [[inset, inset], [w - inset, inset], [w - inset, h - inset], [inset, h - inset]].map(([x, y]) => [x + off(), y + off()]);
  const [top, right, bottom, left] = [side(a, b, amount, roll), side(b, c, amount, roll), side(d, c, amount, roll), side(a, d, amount, roll)];
  const past = () => 3 + roll() * 4;
  const face = [a, ...top, b, ...right, c, ...bottom.toReversed(), d, ...left.toReversed()].map((at) => at.map((n) => n.toFixed(1)).join(" "));
  const paper = { ...pen, roughness: 0, stroke: "none", fill: fill && tone(fill), fillStyle: "solid" };
  return [
    ...(fill ? [rc.path(`M${face.join(" L")} Z`, paper)] : []),
    stroke(what, [[a[0] + off(), a[1] - past()], ...left, ...bottom, [c[0] + past(), c[1] + off()]]),
    stroke(what, [[a[0] - past(), a[1] + off()], ...top, ...right, [c[0] + off(), c[1] + past()]]),
  ];
}

export const figures = {
  frame: { tool: "pen", draw: (what) => box(what) },
  filled: { tool: "pen", draw: (what) => box(what, "sheet") },
  rule: {
    tool: "pen",
    draw: ({ rc, pen, w, h }) => [rc.line(0, h / 2, w, h / 2, { ...pen, strokeWidth: 1 })],
  },
  /** One stroke of a marker, thick in the middle, as it lands and lifts. */
  swipe: {
    tool: "pen",
    draw: ({ rc, pen, tone, w, h }) => {
      const roll = dice(pen.seed);
      const points = Array.from({ length: 9 }, (_, i) => [2 + ((w - 4) * i) / 8, h / 2 + (roll() - 0.5) * 0.8]);
      return [rc.path(ink(points, { size: 5 }), { ...pen, roughness: 0, stroke: "none", fill: tone(pen.stroke), fillStyle: "solid" })];
    },
  },
  underline: {
    draw: ({ rc, pen, w, h }) => {
      const roll = dice(pen.seed);
      const pts = Array.from({ length: 5 }, (_, i) => [4 + ((w - 8) * i) / 4, h / 2 + (roll() - 0.5) * h * 0.7]);
      return [rc.curve(pts, pen)];
    },
  },
  dot: {
    tool: "pen",
    view: [14, 14],
    draw: ({ rc, pen, tone }) => [
      rc.ellipse(7, 7, 11.5, 11, { ...pen, roughness: 0.5, stroke: "none", fill: tone(pen.stroke), fillStyle: "solid" }),
    ],
  },
  arrow: {
    tool: "pen",
    view: [64, 56],
    draw: (what) => [
      stroke(what, [[5, 9], [20, 7], [34, 14], [45, 28], [54, 46]], 3.6),
      stroke(what, [[40, 42], [48, 45], [55, 48], [56, 40], [58, 31]], 3.6),
    ],
  },
  heart: {
    view: [48, 44],
    draw: ({ rc, pen, fill }) => [
      rc.path("M24 40 C8 28 2 18 8 10 C14 2 22 6 24 14 C26 6 34 2 40 10 C46 18 40 28 24 40 Z", {
        ...pen,
        ...fill("tomato"),
      }),
    ],
  },
  /** A heart as small as a word: once around with the marker, and coloured in a little beside the line. */
  love: {
    tool: "pen",
    view: [32, 30],
    draw: (what) => {
      const { rc, pen, tone } = what;
      const round = [[15.5, 9.5], [12, 4.5], [6.5, 4.2], [3.6, 9], [5.6, 15.5], [16.4, 26.4], [26.6, 15], [28.4, 8], [24, 3.6], [18.6, 5.2], [14.6, 11.6]];
      const inside = spline(round.slice(0, -1), 6).map(([x, y]) => `${(x + 0.9).toFixed(1)} ${(y + 0.7).toFixed(1)}`);
      return [
        rc.path(`M${inside.join(" L")} Z`, { ...pen, roughness: 0, stroke: "none", fill: tone("tomato"), fillStyle: "solid" }),
        stroke(what, round, 2.6),
      ];
    },
  },
  /** The key that sends a command, to be pressed. */
  enter: {
    tool: "pen",
    view: [64, 64],
    draw: (what) => [
      ...box({ ...what, w: 64, h: 64 }, "sun"),
      stroke(what, [[47, 18], [48, 27], [46, 36], [41, 39.5], [30, 38.5], [17, 39]], 4.2, "lead"),
      stroke(what, [[28, 27], [22, 33], [16, 39], [22, 44], [29, 50]], 4.2, "lead"),
    ],
  },
  /** One file, with something written in it. */
  flier: {
    tool: "pen",
    view: [48, 60],
    draw: (what) => {
      const roll = dice(what.pen.seed);
      const line = ([y, w]) => stroke(what, [[11, y + roll() * 2], [11 + w / 2, y - 1 + roll() * 2], [11 + w, y + roll() * 2]], 2.2);
      return [...box({ ...what, w: 48, h: 60 }, "sheet"), ...[[15, 25], [26, 21], [36, 26], [46, 13]].map(line)];
    },
  },
  /** Once around something, and a little past where it began. */
  ring: {
    tool: "pen",
    view: [40, 40],
    draw: (what) => {
      const round = loop([20, 20], [16, 15], { from: -120 + (what.pen.seed % 5) * 14, sweep: 400 });
      return [stroke(what, round, 2.8, what.pen.stroke)];
    },
  },
  /** What one looks for things with. */
  glass: {
    tool: "pen",
    view: [24, 24],
    draw: (what) => [stroke(what, loop([10, 10], [6.8, 6.4], { from: 40, sweep: 385 }), 2.5), stroke(what, [[14.8, 15], [18, 17.8], [21.4, 21.6]], 3.2)],
  },
  /** A terminal, as small as a word: its window, and a prompt in it. */
  shell: {
    tool: "pen",
    view: [40, 34],
    draw: (what) => [
      ...box({ ...what, w: 40, h: 34 }, "sun"),
      stroke(what, [[11, 11], [14.5, 14], [17.5, 17], [14, 20], [10.5, 23]], 3, "lead"),
      stroke(what, [[20.5, 23.6], [25, 23], [29.5, 23.5]], 3, "lead"),
    ],
  },
  /** Around once more, from the start. */
  again: {
    tool: "pen",
    view: [24, 24],
    draw: (what) => [stroke(what, [[4.2, 9.4], [8, 4.6], [14, 3.8], [19.4, 7.6], [20.6, 13.4], [17.4, 18.8], [11.6, 20.6], [6.2, 18.4], [3.8, 15]], 2.5), stroke(what, [[3, 2.8], [3.2, 6.4], [3.6, 9.8], [7, 9.8], [10.6, 9.4]], 2.5)],
  },
  /** Gerald on his post in the canal: the one picture of the sample site. */
  heron: {
    view: [480, 320],
    draw: (what) => {
      const { rc, pen, tone } = what;
      const shape = (d, color) => rc.path(d, { ...pen, roughness: 0, stroke: "none", fill: tone(color), fillStyle: "solid" });
      const water = (x, y, long) => stroke(what, [[x, y], [x + long * 0.3, y - 4], [x + long * 0.65, y + 3], [x + long, y - 1]], 5, "sky");
      return [
        shape("M112 72 m-34 0 a34 34 0 1 0 68 0 a34 34 0 1 0 -68 0 Z", "sun"),
        // The post, the legs and the tail, behind the body.
        shape("M214 236 L258 234 L262 320 L212 320 Z", "lead"),
        stroke(what, [[222, 190], [226, 214], [224, 238]], 5, "lead"),
        stroke(what, [[248, 188], [244, 214], [250, 236]], 5, "lead"),
        shape("M196 150 C160 166 132 190 112 222 C150 214 190 204 214 192 Z", "soft"),
        shape("M186 160 C196 132 240 122 270 138 C288 150 284 178 262 190 C232 204 190 196 186 160 Z", "soft"),
        stroke(what, [[258, 148], [280, 130], [276, 108], [258, 92], [262, 72], [280, 66]], 13, "soft"),
        shape("M268 66 C272 52 292 52 298 64 C294 76 276 78 268 66 Z", "soft"),
        shape("M294 62 L356 76 L292 72 Z", "tomato"),
        stroke(what, [[281, 63], [282, 63.5], [283, 64]], 5, "ink"),
        stroke(what, [[274, 56], [256, 52], [240, 58]], 3, "ink"),
        stroke(what, [[206, 156], [232, 168], [258, 164]], 3.5, "ink"),
        water(38, 272, 130),
        water(300, 262, 142),
        water(70, 300, 104),
        water(286, 298, 110),
      ];
    },
  },
  check: {
    tool: "pen",
    view: [24, 24],
    draw: (what) => [stroke(what, [[3.5, 13], [6.5, 16], [9, 19.5], [13, 12], [21, 4]], 3.4, what.pen.stroke)],
  },
  copy: {
    tool: "pen",
    view: [24, 24],
    draw: (what) => [
      // Of the sheet behind, only what the one in front leaves to see.
      stroke(what, [[8.5, 5.5], [8.2, 3], [14, 2.4], [20.6, 3], [21.4, 9], [20.8, 15.6], [18.2, 16]], 2.3),
      stroke(what, [[3.6, 7], [3, 14], [3.6, 20.6], [10, 21.4], [15.6, 20.8], [16.2, 14], [15.6, 8.4], [9, 7.8], [1.8, 8.8]], 2.3),
    ],
  },
};
