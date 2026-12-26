use super::{Metrics, Palette};
use crate::Font;
use crate::scale::{gap, line};
use unspliced::css::Color;

pub const PALETTE: Palette =
    Palette { ground: [0xfb, 0xf7, 0xee], text: [0x2a, 0x25, 0x21], faint: [0x6e, 0x65, 0x5b] };

const GROUND: Color = Palette::colour(PALETTE.ground);
const TEXT: Color = Palette::colour(PALETTE.text);
const FAINT: Color = Palette::colour(PALETTE.faint);

const SHANTELL: Metrics = Metrics { width: 5164, ascent: 10200, descent: 3200 };
const BOLD: Metrics = Metrics { width: 5693, ascent: 10200, descent: 3200 };

unspliced::css! {
    #[unscoped]
    pub mod look;

    @font-face { font-family: "Shantell Sans English"; src: url((Font::SHANTELL_ENGLISH.url)) format("woff2"); font-weight: 400 750; font-display: swap; }
    @font-face { font-family: "Shantell Sans"; src: url((Font::SHANTELL.url)) format("woff2"); font-weight: 400 750; font-display: swap; }
    @font-face { font-family: "Shantell Sans Rest"; src: url((Font::SHANTELL_REST.url)) format("woff2"); font-weight: 400 750; font-display: swap; }
    @font-face { font-family: "Comic Mono"; src: url((Font::COMIC_MONO.url)) format("woff2"); font-display: swap; }
    @font-face { font-family: "Shantell Sans Roboto"; src: local("Roboto"), local("Roboto-Regular"); font-weight: 400; font-style: normal; size-adjust: (Metrics::ROBOTO.size(SHANTELL)); ascent-override: (Metrics::ROBOTO.ascent(SHANTELL)); descent-override: (Metrics::ROBOTO.descent(SHANTELL)); line-gap-override: 0%; }
    @font-face { font-family: "Shantell Sans Roboto"; src: local("Roboto Bold"), local("Roboto-Bold"); font-weight: 750; font-style: normal; size-adjust: (Metrics::ROBOTO_BOLD.size(BOLD)); ascent-override: (Metrics::ROBOTO_BOLD.ascent(BOLD)); descent-override: (Metrics::ROBOTO_BOLD.descent(BOLD)); line-gap-override: 0%; }

    :root {
        --font-body: "Shantell Sans", "Shantell Sans Rest", "Shantell Sans Roboto", "Comic Sans MS", cursive;
        --font-ui: var(--font-body);
        --font-code: "Comic Mono", ui-monospace, monospace;
        --size: 1.125rem;
        --measure: 38rem;
        --bg: (GROUND);
        --fg: (TEXT);
        --muted: (FAINT);
        --rule: color-mix(in srgb, #2a2521 18%, transparent);
        --link: #2a2521;
        --code-bg: #f3ecdd;
        --code-keyword: #a83f76;
        --code-string: #2f6e3f;
        --code-value: #924600;
        --code-name: #1f628f;
        --code-deleted: #b5391f; --code-inserted: #2f6e3f;
        --title-weight: 750;
        --sky: #73bdf0;
        --tomato: #ee6a50;
        --bubble: #f39bc2;
    }

    .english {
        --font-body: "Shantell Sans English", "Shantell Sans Roboto", "Comic Sans MS", cursive;
    }

    .latin {
        --font-body: "Shantell Sans", "Shantell Sans Roboto", "Comic Sans MS", cursive;
    }

    @media screen and (prefers-color-scheme: dark) {
        :root {
            --bg: #1d1a17; --fg: #efeae0; --muted: #aaa397; --link: #efeae0; --code-bg: #2a2622;
            --rule: color-mix(in srgb, #efeae0 18%, transparent);
            --code-keyword: #f2a9c9; --code-string: #a5d6a0; --code-value: #f0b878; --code-name: #8ccaf2; --code-deleted: #f08a74; --code-inserted: #a5d6a0;
            --sky: #8ccaf2; --tomato: #f08a74; --bubble: #f2a9c9;
        }
    }

    html { font-variation-settings: "INFM" 30, "BNCE" 10; }
    :is(article, .intro) h1, article h2, .name { font-variation-settings: "INFM" 100, "BNCE" 60; }
    a { text-decoration: underline; text-decoration-color: var(--sky); text-decoration-thickness: (line::RULE); text-underline-offset: 0.2 em; text-decoration-skip-ink: none; }
    a:hover { text-decoration-color: var(--tomato); }
    :is(article, .intro) h1::after, h1.name::after {
        content: "";
        display: block;
        width: 4.5rem;
        height: 6px;
        margin-top: (gap::THIN);
        border-radius: 60% 40% 55% 45% / 70% 60% 40% 30%;
        background: var(--tomato);
        rotate: -1.5deg;
    }
    blockquote { border-inline-start: (line::BAR) dotted var(--bubble); font-style: normal; }
    .alarm { border-inline-start-color: var(--tomato); }
}
