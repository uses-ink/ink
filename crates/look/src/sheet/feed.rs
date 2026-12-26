//! What a browser shows of the feed, which without a sheet is a tree of tags: what it is, and the titles.

use crate::scale::{gap, leading, line, text};

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    /* The feed is the root, a post what has a title of its own under it. */
    :root {
        display: block;
        color-scheme: light dark;
        background: Canvas;
        color: CanvasText;
        max-width: 38rem;
        margin: 0 auto;
        padding: (gap::DEEP) (gap::WIDE);
        font-family: system-ui, sans-serif;
        line-height: (leading::CLOSE);
        overflow-wrap: anywhere;
    }
    :root * { unicode-bidi: plaintext; }
    :root > * { display: none; }
    :root > ink-note { display: block; margin-bottom: (gap::DEEP); padding: (gap::EVEN); border: (line::HAIR) solid color-mix(in srgb, CanvasText 25%, Canvas); }
    :root > title { display: block; margin-bottom: (gap::WIDE); font-size: (text::HEAD); line-height: (leading::TIGHT); font-weight: bold; }
    :root > :has(> title) { display: block; margin-bottom: (gap::EVEN); }
    :root > :has(> title) > * { display: none; }
    :root > :has(> title) > title { display: block; font-weight: bold; }
    :root > :has(> title) > summary { display: block; color: color-mix(in srgb, CanvasText 65%, Canvas); }
}
