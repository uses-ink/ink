// The picture on top of the README, light and dark: the opening of ink's own front page, as a server at uses.ink shows it.
// `node cover.mjs PROGRAM`, where PROGRAM is ink-server.
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { chromium } from "playwright-core";

const [, , program] = process.argv;
if (!program) throw new Error("say where ink-server is: node cover.mjs PROGRAM");
const site = "uses.ink";
const http = "127.0.0.1:18080";
const root = await mkdtemp(path.join(tmpdir(), "ink-cover-"));
const args = ["run", "--root", root, "--domain", `http://${site}`, "--http.listen", http, "--ssh.listen", "127.0.0.1:12222", "--ssh.port", "22"];
const server = spawn(program, args, { stdio: ["ignore", "ignore", "pipe"] });
try {
  let said = "";
  for await (const words of server.stderr) {
    said += words;
    if (said.includes("ink is up")) break;
  }
  if (!said.includes("ink is up")) throw new Error(`the server did not start:\n${said}`);
  const browser = await chromium.launch({ args: [`--host-resolver-rules=MAP *${site} ${http}`] });
  for (const colorScheme of ["light", "dark"]) {
    const page = await browser.newPage({
      viewport: { width: 1280, height: 900 },
      deviceScaleFactor: 2,
      colorScheme,
      reducedMotion: "reduce",
      // The page takes no style but its own, and the picture needs one.
      bypassCSP: true,
    });
    await page.goto(`http://${site}/`, { waitUntil: "networkidle" });
    for (const frame of page.frames()) await frame.evaluate(() => document.fonts.ready);
    const hero = await page.locator(".hero").boundingBox();
    await page.screenshot({
      path: `../../../.github/cover/${colorScheme}.png`,
      clip: { x: 0, y: hero.y - 24, width: 1280, height: hero.height + 48 },
      // A picture cannot be typed in, so what asks for a name is left out.
      style: ".hero .live, .hero .live + svg { visibility: hidden }",
    });
    await page.close();
  }
  await browser.close();
} finally {
  const gone = once(server, "exit");
  if (server.exitCode === null) {
    server.kill();
    await gone;
  }
  await rm(root, { recursive: true });
}
