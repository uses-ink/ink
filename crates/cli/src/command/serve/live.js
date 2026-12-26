// Asks for the next build and reloads when there is one. Only a page being looked at asks, so open tabs
// do not use up the connections a browser allows one site.
// A post with a mistake in it has no page until it is put right, and the browser loses its place on the short page
// in between. So the place is kept here until the page is long enough to go back to it.
const place = "ink-place:" + location.pathname;
addEventListener("load", () => {
  const left = Number(sessionStorage.getItem(place));
  if (!left || left > document.documentElement.scrollHeight - innerHeight) return;
  sessionStorage.removeItem(place);
  scrollTo(0, left);
});
const reload = () => {
  const kept = sessionStorage.getItem(place);
  // With a place already kept, this is the short page: the browser must not take its top to the next one.
  history.scrollRestoration = kept ? "manual" : "auto";
  if (!kept && scrollY) sessionStorage.setItem(place, scrollY);
  location.reload();
};
const next = new URL("next", document.currentScript.src);
next.search = document.currentScript.dataset.build;
let asking;
const ask = async () => {
  while (document.visibilityState === "visible" && !document.prerendering) {
    asking = new AbortController();
    try {
      const answer = await fetch(next, { signal: asking.signal });
      if (answer.ok) return reload();
    } catch {
      if (asking.signal.aborted) return;
    }
    // The preview is restarting: whatever it serves next is new.
    next.search = "";
    await new Promise((wake) => setTimeout(wake, 500));
  }
};
document.addEventListener("visibilitychange", () => (document.visibilityState === "visible" ? ask() : asking?.abort()));
document.addEventListener("prerenderingchange", ask);
ask();
