//! A page on paper, whatever its look: black on white, with nothing on it that only a screen can use.

use unspliced::css::Ident;

use crate::scale::{gap, line, text};

/// The attribute that says where a link leads.
const HREF: Ident = Ident::new("href");

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    /* Where a page is, which a screen says above it. */
    .printed { display: none; }

    @media print {
        html:root {
            color-scheme: light;
            --bg: #ffffff;
            --fg: #000000;
            --muted: #444444;
            --rule: #bbbbbb;
            --link: #000000;
            --code-bg: #ffffff;
            --measure: 40rem;
            --column: none;
            /* Paper is held closer than a screen stands. */
            font-size: calc(var(--size) * 0.8);
        }
        body { padding: 0; }

        /* Paper leads nowhere, and nobody asks it how long it is. */
        .top nav, .below, .near, .reply, .years, .contents, .anchor, .length, .notes a[href^="#"][aria-label] { display: none; }
        .end { margin-top: (gap::WIDE); padding-top: (gap::EVEN); break-inside: avoid; break-after: avoid; }
        .end:not(:has(> div)) { display: none; }
        .printed { display: block; break-before: avoid; margin: (gap::WIDE) 0 0; font-family: var(--font-ui); font-size: (text::SMALL); color: var(--muted); overflow-wrap: anywhere; }
        /* Where a link to another site leads, unless its words say so. A picture stays as it is. */
        :is(.e-content, .intro, .end > div) a[href^="http"]:not(.bare, :has(img))::after { content: " (" attr((HREF)) ")"; font-size: 0.8 em; color: var(--muted); overflow-wrap: anywhere; }

        h1, h2, h3, h4, h5, h6, .year, dt, .listing > figcaption { break-after: avoid; }
        h1, h2, h3, h4, h5, h6, pre, blockquote, figure, picture, img, tr, .wide, .formula, .posts li, .tiles li, .entries li { break-inside: avoid; }
        p, li { orphans: 3; widows: 3; }
        article img, .intro img { width: auto; max-height: 85vh; }

        /* A list is looked over, so more of it goes on a sheet. */
        .posts li { padding-block: (gap::HAIR); }
        .tiles { grid-template-columns: repeat(3, 1fr); }
        .tiles .lead { display: block; grid-column: auto; aspect-ratio: auto; }
        .lead a, .tiles .lead p { font-size: inherit; }
        .tiles a:not(:has(img)) { aspect-ratio: auto; padding: 0; font-size: inherit; }

        /* Nor does it scroll. */
        pre, .wide, .formula { overflow: visible; }
        pre { border: (line::HAIR) solid var(--rule); box-decoration-break: clone; }
        pre code { white-space: pre-wrap; overflow-wrap: anywhere; }
        /* A column is as wide as its longest word, or an address would push the others off the sheet. */
        th, td { overflow-wrap: break-word; }
        :is(th, td) :is(a, code) { overflow-wrap: anywhere; }
        /* The bar stands left of the code, whose letters stay under one another. */
        .line { width: auto; min-width: 0; margin-inline: calc(-1 * (gap::THIN) - (line::BAR)) 0; padding-inline-start: (gap::THIN); box-shadow: none; border-inline-start: (line::BAR) solid; }
    }
}
