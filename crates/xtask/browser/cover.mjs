// The pictures in the README, light and dark: parts of ink's own front page, as a server at uses.ink shows it.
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
const names = ["front", "send", "looks"]; // the first parts of the page, in its order
const [width, room, round] = [1280, 88, 28]; // `room` is what the page leaves beside its own text
const http = "127.0.0.1:18080";
const root = await mkdtemp(path.join(tmpdir(), "ink-cover-"));
const args = ["run", "--root", root, "--domain", `https://${site}`, "--http.listen", http, "--ssh.listen", "127.0.0.1:12222", "--ssh.port", "22"];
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
      viewport: { width, height: 2400 },
      deviceScaleFactor: 2,
      colorScheme,
      reducedMotion: "reduce",
      // The page takes no style but its own, and the pictures need one.
      bypassCSP: true,
    });
    await page.goto(`http://${site}/`, { waitUntil: "networkidle" });
    for (const frame of page.frames()) await frame.evaluate(() => document.fonts.ready);
    // A picture cannot be typed in or followed, so what asks for a name or an invite is left out.
    await page.addStyleTag({ content: ".hero .live, .hero .live + svg { display: none }" });
    await page.locator(".hero h1 + p").evaluate((words) => { words.textContent = `${words.textContent.split(". ")[0]}.`; });
    // The name of it all, which the page has in its head, stands where the first picture begins.
    await page.evaluate(() => {
      const hero = document.querySelector(".hero");
      const boxes = [...hero.querySelectorAll("svg")].map((drawing) => drawing.getBoundingClientRect()).filter((box) => box.height > 0);
      const logo = document.querySelector("header .logo");
      document.body.append(logo);
      const [left, top] = [hero.querySelector("h1").getBoundingClientRect().left, Math.min(...boxes.map((box) => box.top))];
      Object.assign(logo.style, { position: "absolute", left: `${left}px`, top: `${top}px`, margin: "0" });
    });
    // Words beside a drawing that is taller stand at its middle.
    await page.addStyleTag({ content: ".split { align-items: center }" });
    // The list goes on below the window's edge; here it ends with room to spare.
    await page.frameLocator(".hero iframe").locator("li").evaluateAll((posts) => { for (const post of posts.slice(4)) post.style.visibility = "hidden"; });
    for (const [index, name] of names.entries()) {
      const part = page.locator("section").nth(index);
      // Set on this document alone: a style given to the picture would reach into the frames too.
      await part.evaluate((section) => {
        for (const other of document.querySelectorAll("section, header, footer")) other.style.visibility = other === section ? "visible" : "hidden";
      });
      // Where its drawings and words begin and end, which is not where its box does.
      const { top, bottom } = await part.evaluate((section) => {
        const seen = [...section.querySelectorAll("svg, h1, h2, p, figure, iframe")].filter((item) => item.checkVisibility({ visibilityProperty: true, opacityProperty: true }));
        const boxes = seen.map((item) => item.getBoundingClientRect()).filter((box) => box.height > 0);
        return { top: Math.min(...boxes.map((box) => box.top)), bottom: Math.max(...boxes.map((box) => box.bottom)) };
      });
      const height = Math.round(bottom - top) + 2 * room;
      const shot = await page.screenshot({ clip: { x: 0, y: top - room, width, height } });
      const frame = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 2 });
      await frame.setContent(`<body style="margin:0"><img style="display:block;border-radius:${round}px" width="${width}" src="data:image/png;base64,${shot.toString("base64")}">`);
      await frame.locator("img").evaluate((image) => image.decode());
      await frame.screenshot({ path: `../../../.github/cover/${name}-${colorScheme}.png`, omitBackground: true });
      await frame.close();
    }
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
