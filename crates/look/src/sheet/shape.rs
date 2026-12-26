//! The page every look shares: its ground, its header and its footer.

use crate::scale::{gap, leading, line, text, until};

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    @view-transition { navigation: auto; }
    *, ::before, ::after { box-sizing: border-box; }
    html {
        color-scheme: light dark;
        background: var(--bg);
        color: var(--fg);
        font-family: var(--font-body);
        font-size: var(--size);
        line-height: (leading::LOOSE);
        text-rendering: optimizeLegibility;
        overflow-wrap: break-word;
    }
    body { max-width: var(--measure); margin: 0 auto; padding-block: (gap::DEEP); padding-inline: (gap::WIDE); }
    a {
        color: var(--link);
        text-decoration-color: color-mix(in srgb, var(--link) 70%, transparent);
        text-decoration-thickness: (line::HAIR);
        text-underline-offset: 0.2 em;
    }
    a:hover { text-decoration-color: currentColor; }
    :focus-visible { outline: (line::RULE) solid var(--link); outline-offset: (line::RULE); border-radius: (line::CORNER); }

    .top {
        display: flex;
        flex-wrap: wrap;
        justify-content: space-between;
        align-items: baseline;
        gap: (gap::THIN) (gap::WIDE);
        margin-bottom: (gap::DEEP);
        font-family: var(--font-ui);
        font-size: (text::SMALL);
    }
    .name, .top nav, .below, .top nav a, .below a { min-width: 0; overflow-wrap: anywhere; }
    .name { color: var(--fg); font-weight: var(--title-weight); font-size: (text::BODY); text-decoration: none; }
    /* It heads the front page, as a title does any other. */
    h1.name { margin: 0; font-size: (text::HEAD); line-height: (leading::TIGHT); letter-spacing: -0.015 em; }
    .name a { color: inherit; text-decoration: none; }
    .top nav, .below { display: flex; flex-wrap: wrap; gap: (gap::HAIR) (gap::WIDE); }
    /* A finger needs more than the letters; the room around them stays. */
    a.name, .top nav a, .below a { margin-block: calc(-1 * (gap::THIN)); padding-block: (gap::THIN); }
    .end a { color: inherit; }
    .top nav a, .below a { color: var(--muted); text-decoration: none; }
    .top nav a:hover, .below a:hover { color: var(--fg); }
    .below { flex: 1 0 100%; align-items: baseline; }
    .end .credit { margin-inline-start: auto; }
    .credit strong { font-weight: var(--title-weight); color: var(--fg); }

    .end {
        display: flex;
        flex-wrap: wrap;
        justify-content: space-between;
        gap: (gap::THIN) (gap::WIDE);
        margin-top: (gap::DEEP);
        padding-top: (gap::EVEN);
        border-top: (line::HAIR) solid var(--rule);
        font-family: var(--font-ui);
        font-size: (text::SMALL);
        color: var(--muted);
    }
    .end p { margin: 0; }

    @media (max-width: (until::PHONE)) {
        body { padding: (gap::EVEN); }
        .top { margin-bottom: (gap::WIDE); }
        /* With a second link before it, the one who made the page goes under the rest, from where a line starts. */
        .below a + a:not(.credit) ~ .credit { flex-basis: 100%; margin-inline-start: 0; }
    }
    @media (prefers-reduced-motion: reduce) {
        @view-transition { navigation: none; }
    }
}
