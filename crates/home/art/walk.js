import { CALM, EASE, QUICK } from "./pace.js";

const wait = (time) => new Promise((done) => setTimeout(done, time));

/** One window of the walk. All of it is on the page from the start; this only shows it bit by bit. */
class Scene {
  constructor(pane) {
    this.pane = pane;
    this.face = pane.querySelector("[data-face]");
    this.bits = [...pane.querySelectorAll("[data-line] > *, [data-bit]")];
    this.moves = [];
    this.run = 0;
    const again = pane.querySelector("[data-again]");
    again.hidden = false;
    again.addEventListener("click", () => this.play());
    // Who does not want to wait, or has something of their own to say, sees the end of it.
    pane.querySelector("[data-stage]").addEventListener("click", () => this.finish());
    pane.addEventListener("input", () => this.finish());
  }

  /** Nothing of it is there yet. */
  hold() {
    this.finish();
    delete this.pane.dataset.over;
    for (const bit of this.bits) bit.dataset.yet = "";
  }

  finish() {
    this.run += 1;
    this.moves.splice(0).forEach((move) => move.cancel());
    for (const bit of this.bits) delete bit.dataset.yet;
    for (const caret of this.pane.querySelectorAll("[data-caret]")) delete caret.dataset.on;
    this.pane.dataset.over = "";
  }

  move(element, frames, options) {
    const move = element.animate(frames, options);
    this.moves.push(move);
    // One that was stopped is over too.
    return move.finished.catch(() => {});
  }

  /** As a window opens. */
  open() {
    this.move(this.face, [{ opacity: 0, scale: 0.96, translate: "0 10px" }, { opacity: 1, scale: 1, translate: "0 0" }], { duration: CALM, easing: EASE });
  }

  /** How long before a bit comes: one thinks before typing, and what answers takes a moment. */
  pause(bit) {
    if ("told" in bit.dataset) return 380;
    if ("press" in bit.dataset) return 620;
    if (!bit.parentElement.matches("[data-line]")) return 300;
    if (bit.previousElementSibling) return bit.previousElementSibling.matches("[data-caret]") ? 340 : 0;
    const before = bit.parentElement.previousElementSibling;
    return before && !before.textContent.trim() ? 240 : 50;
  }

  /** Letter by letter, faster and slower as hands are, with the caret after the last. */
  async type(bit) {
    const letters = Math.max(1, bit.textContent.length);
    const beats = Array.from({ length: letters }, () => 0.6 + Math.random() * 0.8);
    const whole = beats.reduce((sum, beat) => sum + beat, 0);
    let at = 0;
    const offsets = [0, ...beats.map((beat) => Math.min(1, (at += beat / whole)))];
    const frames = (make) => offsets.map((offset, n) => ({ offset, easing: "steps(1, end)", ...make(n / letters) }));
    const options = { duration: Math.min(1500, letters * 58) };
    const caret = bit.nextElementSibling;
    const typing = [this.move(bit, frames((far) => ({ clipPath: `inset(0 ${100 - 100 * far}% 0 0)` })), options)];
    // On two lines there is no one place where it would be.
    if (bit.offsetHeight < 2 * caret.offsetHeight) {
      caret.dataset.on = "";
      typing.push(this.move(caret, frames((far) => ({ translate: `${(far - 1) * bit.offsetWidth}px 0` })), options));
    }
    await Promise.all(typing);
    delete caret.dataset.on;
  }

  async play() {
    this.hold();
    const run = this.run;
    for (const bit of this.bits) {
      // Of what is not shown at all, such as another computer, nothing is waited for.
      if (!bit.getClientRects().length) continue;
      const pause = this.pause(bit);
      if (pause) await wait(pause);
      if (run !== this.run) return;
      delete bit.dataset.yet;
      if ("told" in bit.dataset) await this.type(bit);
      if ("press" in bit.dataset) this.move(bit, [{ scale: 1.5, opacity: 0 }, { scale: 0.86, opacity: 1, offset: 0.6 }, { scale: 1 }], QUICK);
      if ("rise" in bit.dataset) await this.move(bit, [{ opacity: 0, translate: "0 22px" }, { opacity: 1, translate: "0 0" }], { duration: CALM, easing: EASE });
      if (run !== this.run) return;
    }
    this.finish();
  }
}

/** Which of the computers this is: the last is for all others. */
function computer(names) {
  const own = navigator.userAgentData?.platform ?? navigator.platform;
  return names.find((input) => own.toLowerCase().includes(input.dataset.system.slice(0, 3))) ?? names.at(-1);
}

/** From nothing to a first page, a window at a time, with the little guy beside it. */
export class Walk {
  constructor(guide, guy, calm) {
    this.guy = guy;
    this.calm = calm;
    this.steps = [...guide.querySelectorAll("[data-pose]")];
    this.said = guide.querySelector("[data-step]");
    this.scenes = [...guide.querySelectorAll("[data-scene]")].map((pane) => new Scene(pane));
    const systems = [...guide.querySelectorAll("[data-system]")];
    const own = computer(systems);
    for (const system of systems) system.checked = system === own;
    guide.addEventListener("change", ({ target }) => {
      if (this.steps.includes(target)) this.go(target);
      else if (target.matches("[data-system]") && !calm.matches) this.scenes[0].play();
    });
    calm.addEventListener("change", () => this.scenes.forEach((scene) => scene.finish()));
    if (calm.matches || !this.steps[0].checked) return;
    // It starts when someone is there to see it.
    const [scene] = this.scenes;
    scene.hold();
    const seen = new IntersectionObserver(([{ isIntersecting }]) => {
      if (!isIntersecting) return;
      seen.disconnect();
      if (this.steps[0].checked && !calm.matches) scene.play();
    }, { threshold: 0.4 });
    seen.observe(scene.face);
  }

  go(step) {
    const at = this.steps.indexOf(step);
    this.said.textContent = `step ${at + 1} of ${this.steps.length}, ${step.getAttribute("aria-label")}`;
    this.guy?.pose(step.dataset.pose, 360, true);
    if (step.dataset.pose === "cheer") this.guy?.cheer();
    this.scenes.forEach((scene) => scene.finish());
    const scene = this.scenes[at];
    // On a phone it is below the steps, out of sight.
    scene.pane.scrollIntoView({ block: "nearest" });
    if (this.calm.matches) return;
    scene.play();
    scene.open();
  }
}
