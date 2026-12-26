import { Browser, each, there } from "./browser.js";
import { Own } from "./own.js";
import { rig } from "./rig.js";
import { Sending } from "./send.js";
import { Walk } from "./walk.js";

const guys = new Map([...document.querySelectorAll("svg[data-rig]")].map((svg) => [svg.dataset.guy, rig(svg)]));
const find = (selector) => document.querySelector(selector);
const calm = matchMedia("(prefers-reduced-motion: reduce)");

// Some browsers paint a frame before its sheets are there.
const frames = [...document.querySelectorAll("iframe")];
const own = new Own(() => [...document.querySelectorAll("[data-who]"), ...frames.filter(there).map((frame) => frame.contentDocument)]);
const show = (frame) => each(frame, (page) => {
  own.say(page);
  frame.dataset.shown = "";
});
frames.forEach(show);

// A frame and the fonts its page asks for are fetched once its part of the page comes into view.
const near = new IntersectionObserver(
  (entries) => {
    for (const { target, isIntersecting } of entries) {
      if (!isIntersecting) continue;
      near.unobserve(target);
      for (const late of target.querySelectorAll("template[data-late]")) {
        const frame = late.content.firstElementChild;
        late.replaceWith(frame);
        frames.push(frame);
        show(frame);
      }
    }
  },
  // Soon enough that they are there when it is.
  { rootMargin: "100px 0px" },
);
for (const section of new Set([...document.querySelectorAll("template[data-late]")].map((late) => late.closest("section")))) near.observe(section);

// What comes into view rises; without this script all of it is there from the start.
document.documentElement.toggleAttribute("data-motion", !calm.matches);
calm.addEventListener("change", () => document.documentElement.toggleAttribute("data-motion", !calm.matches));
const sections = [...document.querySelectorAll("main > section")];
const seen = new IntersectionObserver(
  (entries) => {
    // One jumped over is as good as seen: it is there when they come back up.
    const last = Math.max(...entries.map(({ target, isIntersecting }) => (isIntersecting ? sections.indexOf(target) : -1)));
    for (const section of sections.slice(0, last + 1)) {
      section.dataset.seen = "";
      seen.unobserve(section);
    }
  },
  { rootMargin: "0px 0px -18% 0px" },
);
sections.forEach((section) => seen.observe(section));

const hero = find("[data-hero]");
if (hero) {
  const sending = new Sending(hero, new Browser(hero.querySelector("[data-browser]")), guys.get("stage"));
  const send = () => { if (!calm.matches) sending.play(); };
  const key = hero.querySelector("[data-send]");
  key.hidden = false;
  key.addEventListener("click", send);
  const [name, ...names] = document.querySelectorAll("[data-name]");
  name.previousElementSibling.hidden = true;
  own.take("name", [name, ...names], (input) => { if (input === name) send(); });
  own.take("words", [...document.querySelectorAll("[data-words]")], () => {});
  if (scrollY < innerHeight / 2) send();
}

addEventListener("pointermove", ({ clientX }) => guys.forEach((guy) => guy.watch(clientX)), { passive: true });
for (const [name, guy] of guys) {
  guy.svg.addEventListener("click", () => guy.cheer());
  if (name !== "join") guy.svg.addEventListener("pointerenter", () => guy.wave());
}
const guide = find("[data-steps]");
if (guide) new Walk(guide, guys.get("join"), calm);

for (const button of document.querySelectorAll("button[data-copy]")) {
  // Without this script, or a clipboard, there is nothing it could do.
  if (!navigator.clipboard) break;
  const says = button.nextElementSibling;
  button.hidden = false;
  let clears = 0;
  const tell = (text) => {
    says.textContent = text;
    clearTimeout(clears);
    clears = setTimeout(() => {
      delete button.dataset.done;
      says.textContent = "";
    }, 1400);
  };
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(own.told(button.dataset.copy));
    } catch {
      // The browser did not allow it: selected, one key copies it.
      getSelection().selectAllChildren(button.closest("figure").querySelector("[data-typed]"));
      tell("not copied, but selected");
      return;
    }
    button.dataset.done = "";
    tell("copied");
  });
}
