import rough from "roughjs";
import { figures } from "./figure.js";
import { still } from "./rig.js";

const tools = {
  crayon: { width: 4.2, roughness: 2, bowing: 1.6, stroke: "blue" },
  pen: { width: 1.7, roughness: 0.9, bowing: 0.9, stroke: "ink" },
};

/** What is drawn, where it goes on the page: the figure, its seed, and about how large it is there. */
const wanted = {
  words: { figure: "underline", seed: 5, size: [230, 26], stroke: "tomato" },
  send: { figure: "filled", seed: 11, size: [340, 64] },
  copy: { figure: "copy", seed: 2 },
  check: { figure: "check", seed: 4, stroke: "good" },
  arrow: { figure: "arrow", seed: 8 },
  glass: { figure: "glass", seed: 6 },
  shell: { figure: "shell", seed: 17 },
  again: { figure: "again", seed: 9 },
  desk: { figure: "frame", seed: 91, size: [600, 400] },
  search: { figure: "filled", seed: 37, size: [380, 120] },
  enter: { figure: "enter", seed: 12 },
  flier_1: { figure: "flier", seed: 13 },
  flier_2: { figure: "flier", seed: 14 },
  flier_3: { figure: "flier", seed: 15 },
  ring_1: { figure: "ring", seed: 51, stroke: "tomato" },
  ring_2: { figure: "ring", seed: 52, stroke: "tomato" },
  ring_3: { figure: "ring", seed: 53, stroke: "tomato" },
  ring_4: { figure: "ring", seed: 54, stroke: "tomato" },
  settings: { figure: "filled", seed: 36, size: [420, 200] },
  window: { figure: "frame", seed: 21, size: [480, 400] },
  red: { figure: "dot", seed: 1, stroke: "tomato" },
  yellow: { figure: "dot", seed: 2, stroke: "sun" },
  green: { figure: "dot", seed: 3, stroke: "grass" },
  ways: { figure: "filled", seed: 31, size: [520, 300] },
  rule: { figure: "rule", seed: 43, size: [480, 6], stroke: "soft" },
  tab: { figure: "swipe", seed: 41, size: [60, 8], stroke: "sky" },
  heart: { figure: "heart", seed: 71, stroke: "tomato" },
  love: { figure: "love", seed: 72 },
  heron: { figure: "heron", seed: 61 },
};

/** The little guy, as he is before the script wakes him. */
const guys = { sitting: "sit", thinking: "think", waving: "wave" };

const digits = 1;

/** One figure as strokes: each is a path in a tone of the page, filled, or drawn with a line of some width. */
function draw({ figure: name, seed, size, stroke }) {
  const figure = figures[name];
  const tool = tools[figure.tool ?? "crayon"];
  const [w, h] = figure.view ?? size;
  const make = rough.generator();
  const pen = {
    seed,
    stroke: stroke ?? tool.stroke,
    strokeWidth: tool.width,
    roughness: tool.roughness,
    bowing: tool.bowing,
    disableMultiStroke: true,
    preserveVertices: false,
  };
  const fill = (tone) => ({
    fill: tone,
    fillStyle: "zigzag",
    fillWeight: 3.2,
    hachureGap: 5.5,
    hachureAngle: -38 + (seed % 7) * 9,
  });
  const drawn = figure.draw({ rc: make, pen, fill, w, h, svg: { dataset: {} }, tone: (tone) => tone });
  const strokes = drawn.flatMap(({ sets, options }) =>
    sets.map((set) => {
      const looks = {
        path: { tone: options.stroke, width: options.strokeWidth },
        fillSketch: { tone: options.fill, width: options.fillWeight },
        fillPath: { tone: options.fill, width: null },
      };
      return { d: make.opsToPath(set, digits).trim(), ...looks[set.type] };
    }),
  );
  return { box: [0, 0, w, h], grain: tool === tools.crayon, strokes };
}

const pieces = Object.entries(wanted).map(([name, piece]) => [name, draw(piece)]);
const poses = Object.entries(guys).map(([name, pose]) => [name, still(pose)]);
process.stdout.write(JSON.stringify(Object.fromEntries([...pieces, ...poses, ["mark", still("stand", "head")]])));
