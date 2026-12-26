import { CALM, EASE } from "./pace.js";

const middle = ({ left, top, width, height }) => [left + width / 2, top + height / 2];

/** Sends the folder: its files fly from the command into the window, and the site is there. */
export class Sending {
  constructor(hero, browser, guy) {
    this.hero = hero;
    this.browser = browser;
    this.guy = guy;
    this.busy = false;
    this.from = hero.querySelector("[data-from]");
    this.window = hero.querySelector("[data-browser]");
    this.fliers = [...hero.querySelectorAll("[data-flier]")];
  }

  /** One file on its way, up and over. */
  fly(flier, n) {
    const home = this.hero.getBoundingClientRect();
    const place = (box) => middle(box).map((at, i) => at - [home.left, home.top][i]);
    const [x, y] = place(this.from.getBoundingClientRect());
    const [far, low] = place(this.window.getBoundingClientRect());
    const at = (dx, dy, turn, size) => `translate(${dx}px, ${dy}px) translate(-50%, -50%) rotate(${turn}deg) scale(${size})`;
    const top = Math.min(y, low) - 70 - n * 24;
    return flier.animate(
      [
        { opacity: 0, transform: at(x, y, -10, 0.4) },
        { opacity: 1, transform: at(x + (far - x) * 0.2, y + (top - y) * 0.7, 8 - n * 6, 1), offset: 0.3 },
        { opacity: 1, transform: at(x + (far - x) * 0.65, top, 16 - n * 9, 1), offset: 0.65 },
        { opacity: 0, transform: at(far, low, 4, 0.5) },
      ],
      { duration: 1050, delay: 120 + n * 170, easing: "cubic-bezier(0.45, 0.05, 0.4, 1)", fill: "backwards" },
    ).finished;
  }

  async play() {
    if (this.busy) return;
    this.busy = true;
    this.hero.dataset.sending = "";
    try {
      this.guy?.pose("send", 260);
      await Promise.all([this.browser.open("/"), ...this.fliers.map((flier, n) => this.fly(flier, n))]);
    } finally {
      delete this.hero.dataset.sending;
      this.busy = false;
    }
    this.window.animate([{ scale: 1 }, { scale: 1.015 }, { scale: 1 }], { duration: CALM, easing: EASE });
    for (const [n, part] of this.browser.parts.entries()) {
      part.animate([{ opacity: 0, translate: "0 14px" }, { opacity: 1, translate: "0 0" }], {
        duration: CALM, delay: n * 55, easing: EASE, fill: "backwards",
      });
    }
    this.guy?.pose("sit", 300);
    this.guy?.cheer();
  }
}
