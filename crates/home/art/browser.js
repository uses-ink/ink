/** Whether a frame shows its page yet, and not the empty one it starts with. */
export const there = (frame) => frame.contentDocument?.URL === "about:srcdoc" && frame.contentDocument.readyState === "complete";

/** Calls back for each page a frame shows, the one it shows now included. */
export function each(frame, act) {
  frame.addEventListener("load", () => act(frame.contentDocument));
  if (there(frame)) act(frame.contentDocument);
}

/** The window with a sample site in it: its pages are in this one, and its links lead from one to the next. */
export class Browser {
  constructor(window) {
    this.frame = window.querySelector("iframe");
    this.path = window.querySelector("[data-path]");
    this.pages = new Map([...window.querySelectorAll("template")].map((page) => [page.dataset.route, page.dataset.page]));
    each(this.frame, (page) => page.addEventListener("click", (event) => this.follow(event)));
    this.frame.parentElement.inert = false;
  }

  follow(event) {
    const link = event.target.closest("a[href]");
    if (!link) return;
    event.preventDefault();
    const { pathname } = new URL(link.href);
    if (this.pages.has(pathname)) this.open(pathname);
  }

  /** Shows another page, and says when it is there. */
  open(route) {
    delete this.frame.dataset.shown;
    this.path.textContent = route === "/" ? "" : route;
    return new Promise((there) => {
      this.frame.addEventListener("load", there, { once: true });
      this.frame.srcdoc = this.pages.get(route);
    });
  }

  /** What it shows, from top to bottom. */
  get parts() {
    return [...(this.frame.contentDocument?.querySelectorAll("header, main > *:not(ol), main li") ?? [])];
  }
}
