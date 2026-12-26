use unspliced::css::Color;

use super::{Metrics, Palette};
use crate::Font;
use crate::scale::{gap, leading, line, text, until};

pub const PALETTE: Palette =
    Palette { ground: [0xff, 0xff, 0xff], text: [0x14, 0x13, 0x12], faint: [0x69, 0x65, 0x60] };

const GROUND: Color = Palette::colour(PALETTE.ground);
const TEXT: Color = Palette::colour(PALETTE.text);
const FAINT: Color = Palette::colour(PALETTE.faint);

const NEWSREADER: Metrics = Metrics { width: 4145, ascent: 7350, descent: 2650 };
const BOLD: Metrics = Metrics { width: 4427, ascent: 7350, descent: 2650 };
const ITALIC: Metrics = Metrics { width: 3838, ascent: 7350, descent: 2650 };
const BRICOLAGE: Metrics = Metrics { width: 3315, ascent: 9300, descent: 2700 };

unspliced::css! {
    #[unscoped]
    pub mod look;

    @font-face { font-family: "Bricolage English"; src: url((Font::BRICOLAGE_ENGLISH.url)) format("woff2"); font-weight: 700 800; font-style: normal; font-display: swap; }
    @font-face { font-family: "Bricolage"; src: url((Font::BRICOLAGE.url)) format("woff2"); font-weight: 700 800; font-style: normal; font-display: swap; }
    @font-face { font-family: "Bricolage Rest"; src: url((Font::BRICOLAGE_REST.url)) format("woff2"); font-weight: 700 800; font-style: normal; font-display: swap; }
    @font-face { font-family: "Newsreader English"; src: url((Font::NEWSREADER_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Newsreader"; src: url((Font::NEWSREADER.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Newsreader Rest"; src: url((Font::NEWSREADER_REST.url)) format("woff2"); font-weight: 400 700; font-style: normal; font-display: swap; }
    @font-face { font-family: "Newsreader English"; src: url((Font::NEWSREADER_ITALIC_ENGLISH.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Newsreader"; src: url((Font::NEWSREADER_ITALIC.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Newsreader Rest"; src: url((Font::NEWSREADER_ITALIC_REST.url)) format("woff2"); font-weight: 400 700; font-style: italic; font-display: swap; }
    @font-face { font-family: "Bricolage Arial"; src: local("Arial Bold"), local("Arial-BoldMT"); font-weight: 700 800; font-style: normal; size-adjust: (Metrics::ARIAL_BOLD.size(BRICOLAGE)); ascent-override: (Metrics::ARIAL_BOLD.ascent(BRICOLAGE)); descent-override: (Metrics::ARIAL_BOLD.descent(BRICOLAGE)); line-gap-override: 0%; }
    @font-face { font-family: "Bricolage Roboto"; src: local("Roboto Bold"), local("Roboto-Bold"); font-weight: 700 800; font-style: normal; size-adjust: (Metrics::ROBOTO_BOLD.size(BRICOLAGE)); ascent-override: (Metrics::ROBOTO_BOLD.ascent(BRICOLAGE)); descent-override: (Metrics::ROBOTO_BOLD.descent(BRICOLAGE)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Georgia"; src: local("Georgia"); font-weight: 400; font-style: normal; size-adjust: (Metrics::GEORGIA.size(NEWSREADER)); ascent-override: (Metrics::GEORGIA.ascent(NEWSREADER)); descent-override: (Metrics::GEORGIA.descent(NEWSREADER)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Georgia"; src: local("Georgia Bold"), local("Georgia-Bold"); font-weight: 700; font-style: normal; size-adjust: (Metrics::GEORGIA_BOLD.size(BOLD)); ascent-override: (Metrics::GEORGIA_BOLD.ascent(BOLD)); descent-override: (Metrics::GEORGIA_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Georgia"; src: local("Georgia Italic"), local("Georgia-Italic"); font-weight: 400; font-style: italic; size-adjust: (Metrics::GEORGIA_ITALIC.size(ITALIC)); ascent-override: (Metrics::GEORGIA_ITALIC.ascent(ITALIC)); descent-override: (Metrics::GEORGIA_ITALIC.descent(ITALIC)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Noto"; src: local("Noto Serif"), local("NotoSerif"); font-weight: 400; font-style: normal; size-adjust: (Metrics::NOTO.size(NEWSREADER)); ascent-override: (Metrics::NOTO.ascent(NEWSREADER)); descent-override: (Metrics::NOTO.descent(NEWSREADER)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Noto"; src: local("Noto Serif Bold"), local("NotoSerif-Bold"); font-weight: 700; font-style: normal; size-adjust: (Metrics::NOTO_BOLD.size(BOLD)); ascent-override: (Metrics::NOTO_BOLD.ascent(BOLD)); descent-override: (Metrics::NOTO_BOLD.descent(BOLD)); line-gap-override: 0%; }
    @font-face { font-family: "Newsreader Noto"; src: local("Noto Serif Italic"), local("NotoSerif-Italic"); font-weight: 400; font-style: italic; size-adjust: (Metrics::NOTO_ITALIC.size(ITALIC)); ascent-override: (Metrics::NOTO_ITALIC.ascent(ITALIC)); descent-override: (Metrics::NOTO_ITALIC.descent(ITALIC)); line-gap-override: 0%; }

    :root {
        --font-body: "Newsreader", "Newsreader Rest", "Newsreader Georgia", "Newsreader Noto", "Georgia", serif;
        --font-ui: var(--font-body);
        --font-head: "Bricolage", "Bricolage Rest", "Bricolage Arial", "Bricolage Roboto", "Arial Narrow", sans-serif;
        --font-code: ui-monospace, "SF Mono", "Menlo", "Consolas", monospace;
        --size: 1.2rem;
        --measure: 34rem;
        --bg: (GROUND);
        --fg: (TEXT);
        --muted: (FAINT);
        --rule: #d9d5cf;
        --link: #b8200f;
        --code-bg: #f4f2ee;
        --code-keyword: #b8200f;
        --code-string: #2f6a35;
        --code-value: #875100;
        --code-name: #2b5f8a;
        --code-deleted: #b8200f; --code-inserted: #2f6a35;
        --title-weight: 800;
    }

    .english {
        --font-body: "Newsreader English", "Newsreader Georgia", "Newsreader Noto", "Georgia", serif;
        --font-head: "Bricolage English", "Bricolage Arial", "Bricolage Roboto", "Arial Narrow", sans-serif;
    }

    .latin {
        --font-body: "Newsreader", "Newsreader Georgia", "Newsreader Noto", "Georgia", serif;
        --font-head: "Bricolage", "Bricolage Arial", "Bricolage Roboto", "Arial Narrow", sans-serif;
    }

    @media screen and (prefers-color-scheme: dark) {
        :root {
            --bg: #131211; --fg: #f1eee9; --muted: #a29c94; --rule: #383430; --link: #ff8a73; --code-bg: #201e1c;
            --code-keyword: #ff8a73; --code-string: #a9cf9b; --code-value: #e3b97c; --code-name: #9bc3e6; --code-deleted: #ff8a73; --code-inserted: #a9cf9b;
        }
    }

    .top { align-items: end; border-top: (line::BAR) solid var(--fg); border-bottom: (line::HAIR) solid var(--fg); padding-block: (gap::THIN); font-size: (text::BODY); }
    .name { font-family: var(--font-head); font-size: (text::HEAD); line-height: (leading::TIGHT); letter-spacing: -0.01 em; }
    .top nav a { color: var(--fg); }

    :is(article, .intro) h1, h1.name { font-size: (text::TITLE); line-height: (leading::TIGHT); letter-spacing: -0.02 em; }
    :is(article, .intro) h1, article :is(h2, h3, h4), .posts a, .entries a, .near a { font-family: var(--font-head); font-weight: var(--title-weight); }
    /* The letters of other scripts are as tall as their line. */
    :is(.english, .latin) h1 { line-height: (leading::SOLID); }
    article h2 { font-size: (text::HEAD); }
    article h3 { font-size: (text::LARGE); line-height: (leading::TIGHT); }
    .meta { font-style: italic; }
    /* Only scripts with capitals to speak of are marked for it. */
    article > :is(.meta, .contents) + .e-content > .initial:first-child::first-letter {
        float: inline-start;
        margin-inline-end: 0.08 em;
        font-family: var(--font-head);
        font-weight: var(--title-weight);
        font-size: 5.4 em;
        line-height: 0.82 em;
        text-transform: uppercase;
        color: var(--link);
    }
    blockquote { padding: (gap::EVEN) 0 0; border-inline-start: none; border-top: (line::BAR) solid var(--link); color: var(--fg); font-size: (text::LARGE); line-height: (leading::CLOSE); }
    /* Its bar says which kind it is, as in every look. */
    .callout { padding-block-start: 0; padding-inline-start: (gap::EVEN); border-top: none; border-inline-start-style: solid; border-inline-start-width: (line::BAR); font-size: inherit; line-height: inherit; }

    .year { margin-bottom: 0; padding-bottom: (gap::THIN); border-bottom: (line::HAIR) solid var(--fg); font-family: var(--font-head); font-size: (text::BODY); color: var(--link); }
    .posts { gap: 0; }
    .posts li { display: flex; flex-direction: column; align-items: start; gap: (gap::HAIR); padding-block: (gap::EVEN); border-bottom: (line::HAIR) solid var(--rule); }
    .posts time { order: 1; }
    .posts li > p { margin: 0; font-size: (text::BODY); }
    .posts li > a { padding: 0; font-size: (text::LARGE); line-height: (leading::TIGHT); text-wrap: balance; }
    .posts time, .posts li > span { font-style: italic; }
    .entries a, .near a { font-size: (text::LARGE); line-height: (leading::TIGHT); }
    .near small { font-weight: 400; }
    .end { border-top: (line::BAR) solid var(--fg); }

    @media (max-width: (until::PHONE)) { :is(article, .intro) h1, h1.name { font-size: (text::BANNER); } }
}
