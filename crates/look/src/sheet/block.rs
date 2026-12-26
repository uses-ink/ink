//! What may be wider than the text: code, tables and formulas.

use crate::scale::{gap, leading, line, text};

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    /* Code reads from the left whatever the words around it do. */
    pre, code { direction: ltr; unicode-bidi: isolate; }
    code { font-family: var(--font-code); font-size: 0.86 em; padding: 0.1 em 0.3 em; border-radius: (line::CORNER); background: var(--code-bg); }
    pre { margin: (gap::WIDE) 0; padding: (gap::EVEN); border-radius: (line::CORNER); background: var(--code-bg); overflow-x: auto; font-size: (text::CODE); }
    pre code { padding: 0; background: none; font-size: 1 em; }
    /* What the block is called sits on it, and stands where the code does on a page read from the right too. */
    .listing { margin: (gap::WIDE) 0; direction: ltr; }
    .listing > figcaption { margin: 0; padding: (gap::THIN) (gap::EVEN); border-bottom: (line::HAIR) solid var(--rule); border-radius: (line::CORNER) (line::CORNER) 0 0; background: var(--code-bg); font-family: var(--font-code); font-size: (text::CODE); overflow-wrap: anywhere; }
    .listing > pre { margin: 0; border-radius: 0 0 (line::CORNER) (line::CORNER); }
    /* A line pointed at, across the whole block however far it scrolls. */
    .line { display: block; width: max-content; min-width: calc(100% + 2 * (gap::EVEN)); margin-inline: calc(-1 * (gap::EVEN)); padding-inline: (gap::EVEN); background: none; color: inherit; box-shadow: inset (line::BAR) 0 var(--link); }

    .wide { margin: (gap::WIDE) 0; overflow-x: auto; }
    table {
        width: 100%;
        border-collapse: collapse;
        font-family: var(--font-ui);
        font-size: (text::SMALL);
        font-variant-numeric: tabular-nums;
    }
    th, td { padding: (gap::THIN); border-bottom: (line::HAIR) solid var(--rule); text-align: start; vertical-align: baseline; }
    :is(th, td):first-child { padding-inline-start: 0; }
    :is(th, td):last-child { padding-inline-end: 0; }
    th { font-weight: var(--title-weight); line-height: (leading::CLOSE); color: var(--muted); }
    .right { text-align: end; }
    .center { text-align: center; }
    .whole { white-space: nowrap; }

    .formula { display: block; margin: (gap::WIDE) 0; overflow-x: auto; overflow-y: hidden; }
    .left { text-align: start; }
    .pairs mtd { padding-inline: 0; }
    .pairs mtd, mtd.right { text-align: end; justify-items: end; }
    .pairs mtd:nth-child(even) { text-align: start; justify-items: start; }
    .pairs mtd:nth-child(odd):not(:first-child) { padding-inline-start: 2 em; }
    .tight mtd { padding: 0; }
    .framed { border: (line::HAIR) solid currentColor; padding: 0.2 em; }
    .struck-up { background: linear-gradient(to bottom right, transparent calc(50% - 1px), currentColor calc(50% - 0.3px) calc(50% + 0.3px), transparent calc(50% + 1px)); }
    .struck-down { background: linear-gradient(to top right, transparent calc(50% - 1px), currentColor calc(50% - 0.3px) calc(50% + 0.3px), transparent calc(50% + 1px)); }
    /* A stroke through a term says it is gone, so it goes on paper too, which leaves grounds out. */
    .struck-up, .struck-down { print-color-adjust: exact; }
    .line-start { border-inline-start: (line::HAIR) solid currentColor; }
    .line-end { border-inline-end: (line::HAIR) solid currentColor; }
    .line-above { border-top: (line::HAIR) solid currentColor; }
    mrow.line-above { padding-top: 0.15 em; }
    .line-below { border-bottom: (line::HAIR) solid currentColor; }
    mrow.line-below { padding-bottom: 0.15 em; }

    /* A ground the writer gave a formula is light, as on paper, and so are the words on it dark. */
    @media screen and (prefers-color-scheme: dark) {
        [mathbackground] { color: #000000; }
    }

    /* Shadows are not drawn there, nor the gradient a stroke is made of, unless it keeps its own colours: the
       reader's, then. */
    @media (forced-colors: active) {
        .line { border-inline-start: (line::BAR) solid; }
        .struck-up, .struck-down { forced-color-adjust: none; color: CanvasText; }
    }
}
