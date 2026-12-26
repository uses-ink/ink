use unspliced::css::Color;

use super::text::ASIDE;
use super::{Metrics, Palette};
use crate::Font;
use crate::scale::{gap, until};

pub const PALETTE: Palette =
    Palette { ground: [0xfa, 0xfa, 0xf9], text: [0x17, 0x17, 0x17], faint: [0x67, 0x67, 0x65] };

const GROUND: Color = Palette::colour(PALETTE.ground);
const TEXT: Color = Palette::colour(PALETTE.text);
const FAINT: Color = Palette::colour(PALETTE.faint);

const INSTRUMENT: Metrics = Metrics { width: 4580, ascent: 9700, descent: 2500 };
const BOLD: Metrics = Metrics { width: 4780, ascent: 9700, descent: 2500 };

unspliced::css! {
    #[unscoped]
    pub mod look;

    @font-face { font-family: "Instrument Sans English"; src: url((Font::INSTRUMENT_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Instrument Sans"; src: url((Font::INSTRUMENT.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Instrument Sans Rest"; src: url((Font::INSTRUMENT_REST.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Instrument Sans English"; src: url((Font::INSTRUMENT_ITALIC_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Instrument Sans"; src: url((Font::INSTRUMENT_ITALIC.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Instrument Sans Rest"; src: url((Font::INSTRUMENT_ITALIC_REST.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Instrument Sans Arial"; src: local("Arial"), local("ArialMT"); font-weight: 400; font-style: normal; size-adjust: (Metrics::ARIAL.size(INSTRUMENT)); ascent-override: (Metrics::ARIAL.ascent(INSTRUMENT)); descent-override: (Metrics::ARIAL.descent(INSTRUMENT)); line-gap-override: 0%; }
    @font-face { font-family: "Instrument Sans Arial"; src: local("Arial Bold"), local("Arial-BoldMT"); font-weight: 700; font-style: normal; size-adjust: (Metrics::ARIAL_BOLD.size(BOLD)); ascent-override: (Metrics::ARIAL_BOLD.ascent(BOLD)); descent-override: (Metrics::ARIAL_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Instrument Sans Roboto"; src: local("Roboto"), local("Roboto-Regular"); font-weight: 400; font-style: normal; size-adjust: (Metrics::ROBOTO.size(INSTRUMENT)); ascent-override: (Metrics::ROBOTO.ascent(INSTRUMENT)); descent-override: (Metrics::ROBOTO.descent(INSTRUMENT)); line-gap-override: 0%; }
    @font-face { font-family: "Instrument Sans Roboto"; src: local("Roboto Bold"), local("Roboto-Bold"); font-weight: 700; font-style: normal; size-adjust: (Metrics::ROBOTO_BOLD.size(BOLD)); ascent-override: (Metrics::ROBOTO_BOLD.ascent(BOLD)); descent-override: (Metrics::ROBOTO_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Instrument Sans Roboto"; src: local("Roboto Italic"), local("Roboto-Italic"); font-weight: 400; font-style: italic; size-adjust: (Metrics::ROBOTO_ITALIC.size(INSTRUMENT)); ascent-override: (Metrics::ROBOTO_ITALIC.ascent(INSTRUMENT)); descent-override: (Metrics::ROBOTO_ITALIC.descent(INSTRUMENT)); line-gap-override: 0%; }

    :root {
        --font-body: "Instrument Sans", "Instrument Sans Rest", "Instrument Sans Arial", "Instrument Sans Roboto", system-ui, sans-serif;
        --font-ui: var(--font-body);
        --font-code: ui-monospace, "SF Mono", "Menlo", "Consolas", monospace;
        --size: 1.0625rem;
        --measure: 72rem;
        --column: 33rem;
        --bg: (GROUND);
        --fg: (TEXT);
        --muted: (FAINT);
        --rule: #e3e3e0;
        --link: #17518f;
        --code-bg: #f0f0ee;
        --code-keyword: #8a3b5c;
        --code-string: #2f6a35;
        --code-value: #7d4b00;
        --code-name: #17518f;
        --code-deleted: #a63a2e; --code-inserted: #2f6a35;
        --title-weight: 600;
    }

    .english {
        --font-body: "Instrument Sans English", "Instrument Sans Arial", "Instrument Sans Roboto", system-ui, sans-serif;
    }

    .latin {
        --font-body: "Instrument Sans", "Instrument Sans Arial", "Instrument Sans Roboto", system-ui, sans-serif;
    }

    @media screen and (prefers-color-scheme: dark) {
        :root {
            --bg: #121212; --fg: #ececea; --muted: #9b9b98; --rule: #2d2d2c; --link: #9cc4f0; --code-bg: #1e1e1d;
            --code-keyword: #e0a3bd; --code-string: #a9cf9b; --code-value: #e3b97c; --code-name: #9cc4f0; --code-deleted: #f09a8d; --code-inserted: #a9cf9b;
        }
    }

    article > :not(.e-content), .e-content > *, .intro > *, main > nav, .near { max-width: var(--column); }
    :is(.e-content, .intro) > p:has(> picture:only-child, > img:only-child) { max-width: none; margin-block: (gap::DEEP); }
    :is(.e-content, .intro) > figure:not(.listing) { max-width: none; margin-block: (gap::DEEP); }
    :is(.e-content, .intro) > :is(h2, h3, h4, h5, h6) + :is(figure:not(.listing), p:has(> picture:only-child, > img:only-child)) { margin-top: (gap::THIN); }
    figcaption { max-width: var(--column); }
    /* The page is wide enough for a list beside the text, so it stands within, and pictures leave it its room. */
    @media (min-width: (until::DESK)) {
        @supports selector(details::details-content) {
            .contents.outline { margin-inline-end: 0; }
            article:has(> .outline) > .e-content > :is(figure:not(.listing), p:has(> picture:only-child, > img:only-child)) { max-width: calc(100% - (ASIDE) - (gap::DEEP)); }
        }
    }
    article img { max-height: 92vh; width: auto; border-radius: 0; }
}
