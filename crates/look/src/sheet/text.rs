//! A writing as it is read: headings, paragraphs, pictures, quotes and notes.

use unspliced::css::Dim;

use crate::scale::{gap, icon, leading, line, text, until};

/// How wide what stands beside a text is.
pub const ASIDE: Dim = Dim::rem(13);

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    .intro p { margin: 0 0 (gap::EVEN); }

    :is(article, .intro) h1 {
        margin: 0 0 (gap::WIDE);
        font-size: (text::HEAD);
        line-height: (leading::TIGHT);
        font-weight: var(--title-weight);
        letter-spacing: -0.015 em;
    }
    .meta { margin: calc(-1 * (gap::EVEN)) 0 (gap::WIDE); font-family: var(--font-ui); font-size: (text::SMALL); color: var(--muted); }
    /* As much to press as a line of the text around. */
    .tags a { padding-block: (gap::HAIR); }
    article :is(.tags, .reply) { margin: (gap::DEEP) 0 0; font-family: var(--font-ui); font-size: (text::SMALL); color: var(--muted); }
    article .tags + .reply { margin-top: (gap::HAIR); }
    @media (max-width: (until::PHONE)) {
        .reply a { display: inline-flex; align-items: center; min-height: (icon::TOUCH); }
    }
    article h2 { margin: (gap::DEEP) 0 (gap::THIN); font-size: (text::LARGE); line-height: (leading::TIGHT); font-weight: var(--title-weight); }
    article :is(h3, h4, h5, h6) { margin: (gap::WIDE) 0 (gap::HAIR); font-size: (text::BODY); line-height: (leading::CLOSE); font-weight: var(--title-weight); }
    article :is(h5, h6) { color: var(--muted); }
    /* The heading alone says how far below it anything stands. What has an edge is never nearer than a step: words bring
       the room of their own line with them. */
    article :is(h2, h3, h4, h5, h6) + :is(*, .wide) { margin-top: 0; }
    article :is(h2, h3, h4, h5, h6) + :is(pre, .wide, figure, p:has(> picture:only-child, > img:only-child)) { margin-top: (gap::THIN); }
    article :is(h1, h2, h3, h4, h5, h6) { text-wrap: balance; }
    article p { text-wrap: pretty; }
    /* A long word of a title is parted where its language parts it, before it is cut anywhere. */
    @media (max-width: (until::SLIM)) { :is(article, .intro) :is(h1, h2, h3, h4, h5, h6) { hyphens: auto; } }
    .anchor { margin-inline-start: 0.35 em; font-weight: 400; color: var(--muted); text-decoration: none; opacity: 0; }
    .anchor::after { content: "#"; }
    :is(h2, h3, h4, h5, h6):hover > .anchor, .anchor:focus-visible { opacity: 1; }
    .anchor:hover { color: var(--link); }

    .contents { overflow-wrap: anywhere; margin: 0 0 (gap::WIDE); font-family: var(--font-ui); font-size: (text::SMALL); }
    .contents summary { width: fit-content; margin-block: calc(-1 * (gap::THIN)); padding-block: (gap::THIN); cursor: pointer; color: var(--muted); }
    .contents summary:hover { color: var(--fg); }
    .contents ul, .contents ol { display: grid; grid-template-columns: minmax(0, 1fr); gap: (gap::HAIR); margin: (gap::THIN) 0 0; padding: 0; }
    .contents ul { list-style: none; }
    .contents ol { padding-inline-start: (gap::WIDE); color: var(--muted); }
    .contents b { font-weight: var(--title-weight); color: var(--fg); }
    .contents + .contents { margin-top: calc(-1 * (gap::EVEN)); }
    .contents ul ul { margin-top: (gap::HAIR); padding-inline-start: (gap::EVEN); }
    .contents a { color: var(--fg); text-decoration: none; }
    .contents ul ul a { color: var(--muted); }
    .contents li a:hover { color: var(--link); }
    /* Past all of them to the text, for a keyboard alone. */
    .leap { position: absolute; clip-path: inset(50%); }
    .leap:focus-visible { position: static; clip-path: none; display: block; width: fit-content; margin-bottom: (gap::HAIR); }
    /* Where the window has room, the list of headings stands beside the text and stays there. Elsewhere, and in a browser
       that cannot show what is closed, it is one line to open. */
    @media (min-width: (until::DESK)) {
        @supports selector(details::details-content) {
            .contents.outline {
                position: sticky;
                top: (gap::DEEP);
                float: inline-end;
                width: (ASIDE);
                max-height: calc(100vh - 2 * (gap::DEEP));
                margin-block: 0;
                /* Room for the ring of the keyboard, which would be cut off where this scrolls. */
                padding: (gap::HAIR);
                margin-inline: (gap::DEEP) calc(-1 * (ASIDE) - (gap::DEEP));
                overflow-y: auto;
                line-height: (leading::CLOSE);
            }
            .outline::details-content { content-visibility: visible; }
            .outline summary { display: none; }
            .outline nav > ul { margin-top: 0; }
        }
    }
    article p, article ul, article ol { margin: 0 0 (gap::EVEN); }
    li > :is(ul, ol) { margin-bottom: 0; }
    /* The box stands where the bullet would. */
    li:has(> label > input) { list-style: none; }
    li > label > input { margin-block: 0; margin-inline: -1.35 em 0.4 em; }
    hr { margin: (gap::DEEP) 0; border: 0; border-top: (line::HAIR) solid var(--rule); }
    /* In the home page's words and the footer too, which are in no article. */
    img { max-width: 100%; height: auto; }
    article img, .intro img { border-radius: (line::CORNER); }
    figure { margin: (gap::WIDE) 0; }
    figure > a { display: block; }
    figcaption { margin-top: (gap::THIN); font-family: var(--font-ui); font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--muted); text-wrap: pretty; }
    dl { margin: 0 0 (gap::EVEN); }
    dt { font-weight: var(--title-weight); }
    dd { margin: 0 0 (gap::THIN); padding-inline-start: (gap::WIDE); }
    dd > p { margin: 0 0 (gap::THIN); }

    blockquote { margin: (gap::WIDE) 0; padding-inline-start: (gap::EVEN); border-inline-start: (line::BAR) solid var(--rule); color: var(--muted); font-style: italic; }
    blockquote p { margin: 0 0 (gap::THIN); }
    .callout { border-inline-start-color: var(--muted); font-style: normal; color: var(--fg); }
    /* A paragraph a look may give a large first letter, which it holds. */
    .initial { display: flow-root; }
    .alarm { border-inline-start-color: var(--link); }

    /* A raised number moves no line. */
    sup, sub { line-height: 0; }
    sup a { margin: -0.8 em -0.6 em; padding: 0.8 em 0.6 em; text-decoration: none; font-family: var(--font-ui); font-size: 0.75 em; }
    .notes { margin-top: (gap::DEEP); padding-top: (gap::EVEN); border-top: (line::HAIR) solid var(--rule); font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--muted); }
    .notes ol { margin: 0; padding-inline-start: (gap::WIDE); }
    .notes p { margin: 0; }

    /* A drawing with no ground of its own is drawn for paper: black lines need it in the dark too. */
    .paper { color-scheme: light; }
    @media screen and (prefers-color-scheme: dark) {
        .paper { padding: (gap::EVEN); background: #ffffff; }
    }
}
