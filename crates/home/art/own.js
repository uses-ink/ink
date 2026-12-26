/** What each piece of text said at first. */
const first = new WeakMap();
/** What the sample says, and what the visitor would rather have it say. */
const said = new Map();

/** What someone types, as a name can be: without its accents, and empty when nothing of it can. */
const named = (typed) => typed.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+/, "");
/** What someone types, as a shell takes it between single quotes. */
const quoted = (typed) => typed.replaceAll("'", "\u2019");
const kinds = { name: { read: named, whole: (name) => name.replace(/-+$/, "") }, words: { read: quoted, whole: (words) => words.trim() } };

/** All of the page that is said of the sample, which then is said of the visitor. */
export class Own {
  constructor(roots) {
    /** Gives every place that says it, as they are now. */
    this.roots = roots;
  }

  /** A text of the sample, as the visitor has it. */
  told(text) {
    return [...said].reduce((text, [from, to]) => text.replaceAll(from, () => to), text);
  }

  say(root) {
    const walk = (root.ownerDocument ?? root).createTreeWalker(root, NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) {
      const node = walk.currentNode;
      const text = first.get(node) ?? node.data;
      const next = this.told(text);
      if (next === node.data) continue;
      first.set(node, text);
      node.data = next;
    }
  }

  /** Lets what these inputs hold be changed, in any of them. */
  take(kind, inputs, done) {
    const { read, whole } = kinds[kind];
    const from = inputs[0].value;
    said.set(from, from);
    const fit = () => inputs.forEach((input) => { input.size = Math.max(1, input.value.length); });
    const typed = (input) => {
      // Kept where it was, for a value that is set moves the caret to its end.
      const caret = read(input.value.slice(0, input.selectionStart)).length;
      const next = read(input.value);
      if (next !== input.value) {
        input.value = next;
        input.setSelectionRange(caret, caret);
      }
      said.set(from, whole(next) || from);
      for (const other of inputs) if (other !== input) other.value = said.get(from);
      fit();
      this.roots().forEach((root) => this.say(root));
    };
    for (const input of inputs) {
      // Letters some keyboards make out of several keys are read once they are whole.
      input.addEventListener("input", (event) => { if (!event.isComposing) typed(input); });
      input.addEventListener("compositionend", () => typed(input));
      const settle = () => {
        input.value = said.get(from);
        fit();
      };
      input.addEventListener("blur", settle);
      input.addEventListener("keydown", (event) => {
        // The one that ends a letter made out of several keys is 229 where it is not said to compose.
        if (event.key !== "Enter" || event.isComposing || event.keyCode === 229) return;
        settle();
        done(input);
      });
      input.closest("[data-ask]").hidden = false;
    }
    fit();
  }
}
