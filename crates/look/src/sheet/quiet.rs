use super::{Metrics, Palette};
use crate::Font;
use unspliced::css::Color;

pub const PALETTE: Palette =
    Palette { ground: [0xfb, 0xfa, 0xf7], text: [0x22, 0x20, 0x1c], faint: [0x6f, 0x6a, 0x62] };

const GROUND: Color = Palette::colour(PALETTE.ground);
const TEXT: Color = Palette::colour(PALETTE.text);
const FAINT: Color = Palette::colour(PALETTE.faint);

const LITERATA: Metrics = Metrics { width: 4800, ascent: 11770, descent: 3080 };
const BOLD: Metrics = Metrics { width: 5120, ascent: 11770, descent: 3080 };
const ITALIC: Metrics = Metrics { width: 4530, ascent: 11770, descent: 3080 };

unspliced::css! {
    #[unscoped]
    pub mod look;

    @font-face { font-family: "Literata English"; src: url((Font::LITERATA_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Literata"; src: url((Font::LITERATA.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Literata Rest"; src: url((Font::LITERATA_REST.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Literata English"; src: url((Font::LITERATA_ITALIC_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Literata"; src: url((Font::LITERATA_ITALIC.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Literata Rest"; src: url((Font::LITERATA_ITALIC_REST.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Literata Georgia"; src: local("Georgia"); font-weight: 400; font-style: normal; size-adjust: (Metrics::GEORGIA.size(LITERATA)); ascent-override: (Metrics::GEORGIA.ascent(LITERATA)); descent-override: (Metrics::GEORGIA.descent(LITERATA)); line-gap-override: 0%; }
    @font-face { font-family: "Literata Georgia"; src: local("Georgia Bold"), local("Georgia-Bold"); font-weight: 700; font-style: normal; size-adjust: (Metrics::GEORGIA_BOLD.size(BOLD)); ascent-override: (Metrics::GEORGIA_BOLD.ascent(BOLD)); descent-override: (Metrics::GEORGIA_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Literata Georgia"; src: local("Georgia Italic"), local("Georgia-Italic"); font-weight: 400; font-style: italic; size-adjust: (Metrics::GEORGIA_ITALIC.size(ITALIC)); ascent-override: (Metrics::GEORGIA_ITALIC.ascent(ITALIC)); descent-override: (Metrics::GEORGIA_ITALIC.descent(ITALIC)); line-gap-override: 0%; }
    @font-face { font-family: "Literata Noto"; src: local("Noto Serif"), local("NotoSerif"); font-weight: 400; font-style: normal; size-adjust: (Metrics::NOTO.size(LITERATA)); ascent-override: (Metrics::NOTO.ascent(LITERATA)); descent-override: (Metrics::NOTO.descent(LITERATA)); line-gap-override: 0%; }
    @font-face { font-family: "Literata Noto"; src: local("Noto Serif Bold"), local("NotoSerif-Bold"); font-weight: 700; font-style: normal; size-adjust: (Metrics::NOTO_BOLD.size(BOLD)); ascent-override: (Metrics::NOTO_BOLD.ascent(BOLD)); descent-override: (Metrics::NOTO_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Literata Noto"; src: local("Noto Serif Italic"), local("NotoSerif-Italic"); font-weight: 400; font-style: italic; size-adjust: (Metrics::NOTO_ITALIC.size(ITALIC)); ascent-override: (Metrics::NOTO_ITALIC.ascent(ITALIC)); descent-override: (Metrics::NOTO_ITALIC.descent(ITALIC)); line-gap-override: 0%; }

    :root {
        --font-body: "Literata", "Literata Rest", "Literata Georgia", "Literata Noto", "Georgia", serif;
        --font-ui: system-ui, "Segoe UI", sans-serif;
        --font-code: ui-monospace, "SF Mono", "Menlo", "Consolas", monospace;
        --size: 1.125rem;
        --measure: 38rem;
        --title-weight: 650;
        --bg: (GROUND);
        --fg: (TEXT);
        --muted: (FAINT);
        --rule: #e6e1d8;
        --link: #2b5f8a;
        --code-bg: #f2efe9;
        --code-keyword: #8a3b5c;
        --code-string: #3d6b35;
        --code-value: #875100;
        --code-name: #2b5f8a;
        --code-deleted: #a63a2e; --code-inserted: #3d6b35;
    }

    .english {
        --font-body: "Literata English", "Literata Georgia", "Literata Noto", "Georgia", serif;
    }

    .latin {
        --font-body: "Literata", "Literata Georgia", "Literata Noto", "Georgia", serif;
    }

    @media screen and (prefers-color-scheme: dark) {
        :root {
            --bg: #1a1816; --fg: #e8e3da; --muted: #9d968b; --rule: #34302b; --link: #9bc3e6; --code-bg: #24211f;
            --code-keyword: #e0a3bd; --code-string: #a9cf9b; --code-value: #e3b97c; --code-name: #9bc3e6; --code-deleted: #f09a8d; --code-inserted: #a9cf9b;
        }
    }
}
