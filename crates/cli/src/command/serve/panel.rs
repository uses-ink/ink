//! How what is wrong is drawn over a page of the preview: a published site has none of it.

use look::scale::{gap, leading, line, text};

unspliced::css! {
    #[unscoped]
    pub mod panel;

    /* It stays in sight while the page scrolls and comes to rest below the text at its end, so it hides no last line. */
    [data-wrong] { position: sticky; bottom: (gap::EVEN); margin-block: (gap::EVEN); z-index: 2147483647; max-height: 45vh; overflow: auto; padding: (gap::THIN) (gap::EVEN); border: (line::RULE) solid #c2410c; border-radius: (line::CORNER); background: #fff7ed; color: #1c1917; font-family: ui-monospace, monospace; font-size: (text::SMALL); line-height: (leading::CLOSE); text-align: left; }
    [data-wrong] pre { margin: 0; padding: 0; border: 0; background: none; color: inherit; font: inherit; white-space: pre-wrap; }
    [data-wrong] pre + pre { margin-top: (gap::THIN); }
    @media (prefers-color-scheme: dark) {
        [data-wrong] { background: #292524; color: #fafaf9; }
    }
}
