//! Lists of writings, and the ways from one to the next.

use crate::scale::{gap, leading, text, until};

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    .year {
        margin: (gap::DEEP) 0 (gap::THIN);
        font-family: var(--font-ui);
        font-size: (text::SMALL);
        font-weight: var(--title-weight);
        color: var(--muted);
        font-variant-numeric: tabular-nums;
    }
    /* The days take the room the widest of them needs, in any language, and one year stands under another. */
    .posts { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: (gap::HAIR) (gap::EVEN); }
    .posts li { display: grid; grid-column: 1 / -1; grid-template-columns: subgrid; row-gap: 0; align-items: baseline; }
    /* Its room is part of what is pressed. */
    .posts li > a { padding-block: (gap::HAIR); line-height: (leading::CLOSE); }
    .posts a, .posts li > p, .tiles a, .entries a, .entries p, .near a { min-width: 0; overflow-wrap: anywhere; }
    .posts time, .posts li > span { font-family: var(--font-ui); font-size: (text::SMALL); color: var(--muted); font-variant-numeric: tabular-nums; }
    .posts time { min-width: 6 ch; }
    .posts li > p { grid-column: 2; margin: 0 0 (gap::HAIR); font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--muted); }

    .tiles { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr)); gap: (gap::DEEP) (gap::WIDE); }
    .tiles li { min-width: 0; }
    .tiles a { display: grid; gap: (gap::THIN); color: var(--fg); font-weight: var(--title-weight); line-height: (leading::CLOSE); text-decoration: none; }
    .tiles a:hover { color: var(--link); }
    .tiles img { display: block; width: 100%; height: auto; aspect-ratio: 4 / 3; object-fit: cover; }
    /* A post with no picture is a box of the same shape, so the wall has no holes. */
    .tiles a:not(:has(img)) { grid-template-columns: minmax(0, 1fr); aspect-ratio: 4 / 3; align-content: end; padding: (gap::EVEN); font-size: (text::LARGE); line-height: (leading::TIGHT); background: var(--code-bg); }
    .tiles li > p { margin: (gap::HAIR) 0 0; font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--muted); }
    .tiles time { font-size: (text::SMALL); color: var(--muted); }

    /* The newest leads: as wide as the page, and where there is room its words are beside its picture. */
    .lead { grid-column: 1 / -1; }
    .lead a { font-size: (text::HEAD); line-height: (leading::TIGHT); text-wrap: balance; }
    .lead img { aspect-ratio: 3 / 2; }
    .tiles .lead p { font-size: (text::BODY); }
    @media (min-width: (until::TABLET)) {
        .lead { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); grid-template-rows: auto auto 1fr; gap: (gap::THIN) (gap::WIDE); }
        .lead a { grid-area: 1 / 1 / -1 / -1; grid-template-columns: subgrid; grid-template-rows: subgrid; gap: inherit; }
        .lead a > :is(picture, img) { grid-area: 1 / 1 / -1 / 2; }
        /* Firefox gives the rows the height of the file, not of the picture as it is drawn: two columns of three, 3 to 2. */
        .lead:has(img) { justify-self: stretch; aspect-ratio: 9 / 4; }
        .lead a > span { grid-area: 1 / 2; }
        .lead > p { grid-area: 2 / 2; }
        .tiles .lead > p { margin: 0; }
        .lead > time { grid-area: 3 / 2; }
    }

    .entries { list-style: none; margin: (gap::DEEP) 0 0; padding: 0; display: grid; gap: (gap::EVEN); }
    .entries li { min-width: 0; }
    .entries a { color: var(--fg); font-weight: var(--title-weight); line-height: (leading::CLOSE); text-decoration: none; }
    .entries a:hover { color: var(--link); }
    .entries p { margin: 0; font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--muted); }

    .posts a { color: var(--fg); text-decoration: none; }
    .posts a:hover { color: var(--link); }

    .near { display: grid; grid-template-columns: 1fr 1fr; gap: (gap::WIDE); margin-top: (gap::DEEP); }
    .near a { display: grid; align-content: start; gap: (gap::HAIR); line-height: (leading::CLOSE); color: var(--fg); text-decoration: none; }
    .near a:hover { color: var(--link); }
    .near a:only-child { grid-column: 1 / -1; }
    .near small { font-family: var(--font-ui); font-size: (text::SMALL); color: var(--muted); }
    .older { text-align: end; grid-column: 2; }
    .years { display: flex; flex-wrap: wrap; gap: (gap::HAIR) (gap::WIDE); margin-top: (gap::DEEP); font-family: var(--font-ui); font-size: (text::SMALL); font-variant-numeric: tabular-nums; }
    .years a { margin-block: calc(-1 * (gap::THIN)); padding-block: (gap::THIN); color: var(--muted); text-decoration: none; }
    .years a:hover { color: var(--fg); }
    .years + .near { margin-top: (gap::WIDE); }
    .near a { text-wrap: balance; }

    /* Beside its day, a title would have room for a few letters only. */
    @media (max-width: (until::SLIM)) {
        .posts { row-gap: (gap::EVEN); }
        .posts li > :is(time, span, a, p) { grid-column: 1 / -1; }
    }
}
