// Looks at ink's own pages of a running server, `node front.mjs http://127.0.0.1:8311`: fails when a page, or anything in
// it, is wider than its room, when a hand of cards stays empty, when a phone is shown what only a keyboard can do, or when
// more than the budget is fetched before anyone scrolls. `ENGINE=firefox` or `ENGINE=webkit` looks in that engine; what
// only Chromium can be asked, large letters in WebKit and the budget, is left to it.
import * as engines from "playwright-core";

const [site] = process.argv.slice(2);
if (!site) throw new Error("say where the server is");
const widths = [320, 360, 390, 768, 1280];
const budget = 400_000;
const engine = process.env.ENGINE ?? "chromium";
const browser = await engines[engine].launch();
// A phone whose reader has set letters twice as large, in the browser: a page cannot do that to itself.
const twice = {
  chromium: { args: ["--blink-settings=defaultFontSize=32"] },
  firefox: { firefoxUserPrefs: { "font.size.variable.x-western": 32 } },
}[engine];
const large = twice && (await engines[engine].launch(twice));
const views = [...widths.map((width) => [browser, width]), ...(large ? [[large, 320]] : [])];
const wrong = [];
let seen = 0;
try {
  const index = await browser.newPage();
  await index.goto(new URL("/docs/", site).href);
  const links = () => index.$$eval("nav[aria-label='what is in here'] a", (links) => links.map((link) => new URL(link.href).pathname));
  const docs = await links();
  for (const group of [...docs]) {
    await index.goto(new URL(group, site).href);
    docs.push(...(await links()));
  }
  await index.close();
  for (const path of ["/", "/docs/", ...docs, "/nowhere/"]) {
    await Promise.all(views.map(async ([by, width]) => {
      const tab = await by.newPage({ viewport: { width, height: 844 } });
      await tab.goto(new URL(path, site).href);
      await tab.evaluate(() => document.fonts.ready);
      const at = by === large ? `${width} with large letters` : width;
      const [wide, long] = await tab.evaluate(() => {
        const scrolls = (part) => part && (["auto", "scroll"].includes(getComputedStyle(part).overflowX) || scrolls(part.parentElement));
        return [
          document.documentElement.scrollWidth,
          // What scrolls by itself may be as long as it likes.
          [...document.querySelectorAll("main :is(p, h1, h2, code, label, .typed, .row, .tabs, .command)")]
            .filter((part) => part.checkVisibility({ visibilityProperty: true }) && !scrolls(part) && part.getBoundingClientRect().right > innerWidth)
            .map((part) => part.innerText.trim()),
        ];
      });
      if (path === "/" && by === browser && !(await tab.locator("[data-name]").first().isVisible())) wrong.push(`the name cannot be typed at ${width}`);
      if (wide > width) wrong.push(`${path} is ${wide} wide in a window of ${at}`);
      wrong.push(...long.map((line) => `${path} at ${at}: this runs out of the page: ${line}`));
      seen += 1;
      await tab.close();
    }));
  }
  // The sample ends between two of its rows. A box of a line has room above and below its letters, which may go.
  for (const width of [320, 360, 375, 384, 390, 393, 412, 430, 768, 1024, 1100, 1280]) {
    const tab = await browser.newPage({ viewport: { width, height: 844 } });
    await tab.goto(new URL("/", site).href);
    const frame = tab.locator(".window iframe[data-shown]");
    await frame.waitFor({ timeout: 5000 });
    // Before its load is over no font is asked for yet, and a stand-in breaks the lines elsewhere.
    await frame.contentFrame().locator("body").evaluate(async () => {
      if (document.readyState !== "complete") await new Promise((done) => addEventListener("load", done));
      await document.fonts.ready;
    });
    const cut = await frame.contentFrame().locator(".posts a").evaluateAll((rows) => rows
      .filter((row) => [...row.getClientRects()].some(({ top, bottom, height }) => top + height / 4 < innerHeight && bottom - height / 4 > innerHeight))
      .map((row) => row.textContent.trim()));
    wrong.push(...cut.map((row) => `the sample at ${width} is cut through: ${row}`));
    await tab.close();
  }
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled, viewport: { width: 1280, height: 844 } });
    const tab = await context.newPage();
    await tab.goto(new URL("/", site).href);
    // Each frame that has its page and its letters by the time it is looked at.
    const cards = tab.locator(".deck iframe");
    await tab.locator(".deck").scrollIntoViewIfNeeded();
    await cards.first().waitFor({ state: "attached", timeout: 5000 }).catch(() => {});
    const titles = await Promise.all((await cards.all()).map((card) => card.contentFrame().locator("h1").last().innerText({ timeout: 5000 }).catch(() => "")));
    if (titles.length !== 6 || !titles.every(Boolean)) wrong.push(`the hand of looks shows ${titles.filter(Boolean).length} of 6 pages, scripts ${javaScriptEnabled ? "on" : "off"}`);
    await context.close();
  }
  for (const [name, viewport] of Object.entries({ upright: { width: 390, height: 844 }, "on its side": { width: 844, height: 390 } })) {
    // Firefox is no phone to Playwright, and is asked at a desk only.
    if (engine === "firefox") break;
    const context = await browser.newContext({ viewport, hasTouch: true, isMobile: true });
    const tab = await context.newPage();
    await tab.goto(new URL("/#join", site).href);
    if (!(await tab.locator(".handheld").isVisible())) wrong.push(`a phone ${name} is not told to find a keyboard`);
    if (await tab.locator(".launch").getByText("press ").filter({ visible: true }).count()) wrong.push(`a phone ${name} is told which keys to press`);
    await context.close();
  }
  for (const width of engine === "chromium" ? [390, 1280] : []) {
    const context = await browser.newContext({ viewport: { width, height: 844 } });
    const tab = await context.newPage();
    const protocol = await context.newCDPSession(tab);
    await protocol.send("Network.enable");
    let bytes = 0;
    protocol.on("Network.loadingFinished", ({ encodedDataLength }) => (bytes += encodedDataLength));
    await tab.goto(new URL("/", site).href, { waitUntil: "networkidle" });
    console.log(`the front page at ${width}: ${bytes} bytes before scrolling`);
    if (bytes > budget) wrong.push(`the front page at ${width} takes ${bytes} bytes before scrolling: the budget is ${budget}`);
    await context.close();
  }
} finally {
  await browser.close();
  await large?.close();
}
console.log(wrong.length ? wrong.join("\n") : `${seen} views fit`);
process.exitCode = wrong.length ? 1 : 0;
