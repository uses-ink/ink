// Builds one folder of hostile words in every look, and fails when a page of it is wider than its window.
// `ENGINE=firefox` or `ENGINE=webkit` looks in that engine, once `pnpm exec playwright-core install` has fetched it.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import * as engines from "playwright-core";

const ink = process.env.INK ?? path.resolve("../../../target/debug/ink");
const looks = ["quiet", "plain", "mono", "magazine", "gallery", "crayon"];
const word = "Donaudampfschifffahrtsgesellschaftskapitänsmütze";
const posts = {
  "_readme.md": `![a wall](wall.svg)\n`,
  "_footer.md": `![a wall](wall.svg "A wall")\n`,
  "wall.svg": `<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="2400"><path d="M0 0L1600 2400" stroke="#000000" stroke-width="8"/></svg>`,
  "2026-03-02-salam.md": `# مرحبا\n\nهذا نص مع ${word} في وسطه.\n\n- واحد\n\n> [!NOTE]\n> ملاحظة.\n`,
  "2026-03-01-said.md": `---\ndescription: A ${word} is what it says of itself.\ntags: [${word}]\n---\n# Said\n\n![a box](box.svg "A ${word} under a picture")\n\n\`\`\`sh title="a/very/long/path/to/${word}.sh" {1}\necho ${"code ".repeat(40)}\n\`\`\`\n\n${word}\n: A ${word}.\n`,
  "box.svg": `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="400"><path d="M0 200h1200" stroke="#000000" stroke-width="8"/></svg>`,
  "2026-02-01-words.md": `# The ${word}\n\nA ${word} in a sentence.[^1]\n\n[^1]: ${word}.\n`,
  "2026-01-01-shapes.md": `# Ordinary words for people who hate maths\n\n| a | b | ${word} |\n|---|---|---|\n| 1 | 2 | 3 |\n\n\`\`\`\n${"code ".repeat(40)}\n\`\`\`\n\n- one\n  - ${word}\n\n$$a = \\sum_{i=1}^{n} b_i + \\sum_{i=1}^{n} c_i + \\sum_{i=1}^{n} d_i$$\n`,
};
const types = { ".html": "text/html", ".css": "text/css", ".woff2": "font/woff2", ".svg": "image/svg+xml" };

const root = fs.mkdtempSync(path.join(os.tmpdir(), "ink-fit-"));
const [folder, out] = ["folder", "out"].map((name) => path.join(root, name));
for (const look of looks) {
  fs.mkdirSync(path.join(folder, look), { recursive: true });
  fs.writeFileSync(path.join(folder, look, "_ink.toml"), `look = "${look}"\n`);
  for (const [name, text] of Object.entries(posts)) fs.writeFileSync(path.join(folder, look, name), text);
}
execFileSync(ink, ["build", folder, "--out", out, "--address", "https://fit.test"], { stdio: ["ignore", "ignore", "inherit"] });

const server = http.createServer((request, reply) => {
  const file = path.join(out, decodeURI(request.url), request.url.endsWith("/") ? "index.html" : "");
  if (!fs.existsSync(file)) return reply.writeHead(404).end();
  reply.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(reply);
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await engines[process.env.ENGINE ?? "chromium"].launch();
const wide = [];
let seen = 0;
const see = async (look, page, width, scale) => {
  const tab = await browser.newPage({ viewport: { width, height: 800 } });
  const answer = await tab.goto(`http://127.0.0.1:${server.address().port}/${look}/${page}`);
  if (!answer.ok()) throw new Error(`${look}/${page}: ${answer.status()}`);
  await tab.addStyleTag({ content: `html { font-size: calc(var(--size) * ${scale}) !important; }` });
  await tab.evaluate(() => document.fonts.ready);
  const found = await tab.evaluate(() => document.documentElement.scrollWidth);
  if (found > width) wide.push(`${look}/${page} is ${found} wide in a window of ${width}, text at ${scale * 100}%`);
  seen += 1;
  await tab.close();
};
try {
  for (const look of looks) {
    const pages = ["", "words/", "shapes/", "said/", "salam/"].flatMap((page) => [[320, 1], [360, 1], [390, 2], [1280, 1]].map((size) => [page, ...size]));
    await Promise.all(pages.map((page) => see(look, ...page)));
  }
  await see(".", "404.html", 320, 1);
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
  fs.rmSync(root, { recursive: true });
}
console.log(wide.length ? wide.join("\n") : `${seen} pages fit`);
process.exitCode = wide.length ? 1 : 0;
